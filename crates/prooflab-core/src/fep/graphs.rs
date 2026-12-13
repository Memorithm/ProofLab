//! Finite reconstruction with one write per trial at most. A successful replay is
//! evidence conditional on a faithful, static device. It never sets a proof status.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub output: usize,
    pub ports: Vec<usize>,
}

impl Path {
    fn root(output: usize) -> Self {
        Self {
            output,
            ports: vec![],
        }
    }

    fn next(&self, port: usize) -> Self {
        let mut path = self.clone();
        path.ports.push(port);
        path
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    pub outputs: Vec<usize>,
    pub ports: Vec<Vec<usize>>,
}

impl Graph {
    /// Follow a finite path, even on a cyclic graph.
    #[must_use]
    pub fn route(&self, path: &Path) -> Option<usize> {
        let mut v = *self.outputs.get(path.output)?;
        for &i in &path.ports {
            v = *self.ports.get(v)?.get(i)?;
        }
        (v < self.ports.len()).then_some(v)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    pub graph: Graph,
    pub representatives: Vec<Path>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Budget,
    UnreliableRead,
    InvalidCandidate,
    Disagreement,
}

/// Each call resets the device, optionally writes at the first path, then reads
/// at the second. A missing reply is distinct from a reliable phase zero.
pub struct Trials<F> {
    probe: F,
    remaining: usize,
}

impl<F: FnMut(Option<&Path>, &Path) -> Option<u8>> Trials<F> {
    pub fn new(probe: F, budget: usize) -> Self {
        Self {
            probe,
            remaining: budget,
        }
    }

    fn read(&mut self, write: Option<&Path>, query: &Path) -> Result<u8, Error> {
        self.remaining = self.remaining.checked_sub(1).ok_or(Error::Budget)?;
        match (self.probe)(write, query) {
            Some(phase @ (0 | 1 | 3)) => Ok(phase),
            _ => Err(Error::UnreliableRead),
        }
    }

    fn classify(&mut self, reps: &mut Vec<Path>, q: Path) -> Result<Option<usize>, Error> {
        match self.read(None, &q)? {
            0 => return Ok(None),
            1 => {}
            _ => return Err(Error::UnreliableRead),
        }
        for (index, p) in reps.iter().enumerate() {
            match self.read(Some(p), &q)? {
                3 => return Ok(Some(index)),
                1 => {}
                _ => return Err(Error::UnreliableRead),
            }
        }
        let index = reps.len();
        reps.push(q);
        Ok(Some(index))
    }

    /// Explore in discovery order and replay all certificate checks from scratch.
    /// The budget covers both stages, including probes of missing ports.
    ///
    /// # Errors
    /// Fails on an exhausted budget, missing or inconsistent replies or failed replay.
    pub fn discover(&mut self, output_count: usize) -> Result<Certificate, Error> {
        let mut representatives = vec![];
        let mut outputs = vec![];
        for i in 0..output_count {
            outputs.push(
                self.classify(&mut representatives, Path::root(i))?
                    .ok_or(Error::UnreliableRead)?,
            );
        }
        let mut ports = vec![];
        while ports.len() < representatives.len() {
            let mut row = vec![];
            loop {
                let q = representatives[ports.len()].next(row.len());
                let Some(v) = self.classify(&mut representatives, q)? else {
                    break;
                };
                row.push(v);
            }
            ports.push(row);
        }
        let c = Certificate {
            graph: Graph { outputs, ports },
            representatives,
        };
        self.replay(output_count, &c)?;
        Ok(c)
    }

    fn expect(&mut self, p: Option<&Path>, q: &Path, phase: u8) -> Result<(), Error> {
        if self.read(p, q)? != phase {
            return Err(Error::Disagreement);
        }
        Ok(())
    }

    /// Independently check the claimed graph using only paths and fresh replies.
    /// The number of outputs must come from the device contract.
    ///
    /// # Errors
    /// Rejects a malformed or contradicted certificate and incomplete experiments.
    pub fn replay(&mut self, output_count: usize, c: &Certificate) -> Result<(), Error> {
        let g = &c.graph;
        let reps = &c.representatives;
        if g.outputs.len() != output_count
            || g.ports.len() != reps.len()
            || g.outputs
                .iter()
                .chain(g.ports.iter().flatten())
                .any(|&v| v >= reps.len())
            || reps.iter().enumerate().any(|(v, p)| g.route(p) != Some(v))
        {
            return Err(Error::InvalidCandidate);
        }
        for (i, &v) in g.outputs.iter().enumerate() {
            self.expect(Some(&reps[v]), &Path::root(i), 3)?;
        }
        for (v, p) in reps.iter().enumerate() {
            for (w, q) in reps.iter().enumerate() {
                self.expect(Some(p), q, if v == w { 3 } else { 1 })?;
            }
            for (i, &w) in g.ports[v].iter().enumerate() {
                self.expect(Some(&reps[w]), &p.next(i), 3)?;
            }
            self.expect(None, &p.next(g.ports[v].len()), 0)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(g: &Graph) -> impl FnMut(Option<&Path>, &Path) -> Option<u8> + '_ {
        move |p, q| {
            Some(match g.route(q) {
                None => 0,
                Some(v) if p.and_then(|path| g.route(path)) == Some(v) => 3,
                Some(_) => 1,
            })
        }
    }

    #[test]
    fn cycles_aliases_parallel_ports_and_hidden_vertices() {
        let g = Graph {
            outputs: vec![2, 2, 0],
            ports: vec![vec![2], vec![1], vec![0, 0, 2]],
        };
        let c = Trials::new(device(&g), 100).discover(3).unwrap();
        assert_eq!(c.graph.outputs, [0, 0, 1]);
        assert_eq!(c.graph.ports, [vec![1, 1, 0], vec![0]]);
        Trials::new(device(&g), 13).replay(3, &c).unwrap();
        assert_eq!(
            Trials::new(device(&g), 12).replay(3, &c),
            Err(Error::Budget)
        );
        let empty = Trials::new(device(&g), 0).discover(0).unwrap();
        assert!(empty.graph.ports.is_empty());
    }

    #[test]
    fn replay_rejects_truncation_reordering_and_bad_indices() {
        let g = Graph {
            outputs: vec![0, 1],
            ports: vec![vec![0, 1], vec![]],
        };
        let mut trials = Trials::new(device(&g), 100);
        let mut c = trials.discover(2).unwrap();
        assert_eq!(trials.replay(1, &c), Err(Error::InvalidCandidate));
        c.graph.ports[0].swap(0, 1);
        assert_eq!(trials.replay(2, &c), Err(Error::Disagreement));
        c.graph.ports[0] = vec![0];
        assert_eq!(trials.replay(2, &c), Err(Error::Disagreement));
        c.graph.ports[0].push(2);
        assert_eq!(trials.replay(2, &c), Err(Error::InvalidCandidate));
    }

    #[test]
    fn a_split_shared_vertex_fails_even_with_matching_degrees() {
        let shared = Graph {
            outputs: vec![0, 0],
            ports: vec![vec![]],
        };
        let split = Graph {
            outputs: vec![0, 1],
            ports: vec![vec![], vec![]],
        };
        let c = Trials::new(device(&split), 30).discover(2).unwrap();
        assert_eq!(
            Trials::new(device(&shared), 30).replay(2, &c),
            Err(Error::Disagreement)
        );
    }

    #[test]
    fn all_three_vertex_graphs_with_two_outputs_and_degree_at_most_two() {
        let mut rows = vec![vec![]];
        for i in 0..3 {
            rows.push(vec![i]);
            rows.extend((0..3).map(|j| vec![i, j]));
        }
        let mut checked = 0;
        for mut code in 0..rows.len().pow(3) {
            let ports: Vec<_> = (0..3)
                .map(|_| {
                    let row = rows[code % rows.len()].clone();
                    code /= rows.len();
                    row
                })
                .collect();
            for a in 0..3 {
                for b in 0..3 {
                    let g = Graph {
                        outputs: vec![a, b],
                        ports: ports.clone(),
                    };
                    let c = Trials::new(device(&g), 64).discover(2).unwrap();
                    // This test alone may inspect the original vertex identities.
                    let ids: Vec<_> = c
                        .representatives
                        .iter()
                        .map(|p| g.route(p).unwrap())
                        .collect();
                    assert_eq!(
                        c.graph.outputs.iter().map(|&v| ids[v]).collect::<Vec<_>>(),
                        g.outputs
                    );
                    for (v, &id) in ids.iter().enumerate() {
                        assert!(!ids[..v].contains(&id));
                        assert_eq!(
                            c.graph.ports[v].iter().map(|&w| ids[w]).collect::<Vec<_>>(),
                            g.ports[id]
                        );
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 19_773);
    }

    #[test]
    fn bounded_and_fail_closed() {
        for reply in [None, Some(0), Some(2), Some(3), Some(255)] {
            assert_eq!(
                Trials::new(|_, _| reply, 5).discover(1),
                Err(Error::UnreliableRead)
            );
        }
        assert_eq!(
            Trials::new(|_, _| Some(1), 10).discover(1),
            Err(Error::Budget)
        );
    }
}
