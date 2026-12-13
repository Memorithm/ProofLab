import ProofLab.FEP.Active

namespace FEP.Active

variable {V : Type} {r : Nat} [DecidableEq V] {G : Network V r}

/-- State of the discovery process. Only paths and replies occur in its transitions.
    The queue contains the roots initially, then extensions in port order. -/
def children (p : Path r) (d : Nat) : List (Path r) :=
  (List.range d).map (Path.next p)

def Scan (G : Network V r) (p : Path r) (d : Nat) : Prop :=
  (∀ i, i < d → probe G [] (.next p i) = 1) ∧ probe G [] (.next p d) = 0

inductive Run (G : Network V r) : List (Path r) → List (Path r) → List (Path r) → Prop where
  | done {seen} : Run G seen [] seen
  | absent {seen q todo final} : probe G [] q = 0 →
      Run G seen todo final → Run G seen (q :: todo) final
  | known {seen q todo final p} : p ∈ seen → probe G [p] q = 3 →
      Run G seen todo final → Run G seen (q :: todo) final
  | fresh {seen q todo final d} : probe G [] q = 1 →
      (∀ p, p ∈ seen → probe G [p] q = 1) → Scan G q d →
      Run G (q :: seen) (todo ++ children q d) final → Run G seen (q :: todo) final

def Distinct (G : Network V r) : List (Path r) → Prop
  | [] => True
  | p :: ps => route G p ∉ ps.map (route G) ∧ Distinct G ps

theorem scanPorts {p : Path r} {v : V} (hp : route G p = some v) :
    Scan G p (G.ports v).length := by
  have step (i : Nat) : route G (.next p i) = (port (G.ports v) i) := by
    rw [route, hp]
    rfl
  constructor
  · intro i hi
    change read [] (route G (.next p i)) = 1
    obtain ⟨_, e⟩ := inside hi
    rw [step, e, read, mark]
    rfl
  · change read [] (route G (.next p (G.ports v).length)) = 0
    rw [step, beyond (Nat.le_refl _)]
    rfl

omit [DecidableEq V] in
private theorem shrink {v : V} {xs : List V} (h : v ∈ xs) :
    ∃ ys : List V, ys.length < xs.length ∧ ∀ w, w ≠ v → w ∈ xs → w ∈ ys := by
  induction h with
  | head xs =>
    refine ⟨xs, Nat.lt_succ_self _, ?_⟩
    intro w ne hw
    cases hw with
    | head => exact False.elim (ne rfl)
    | tail _ hm => exact hm
  | tail x _ ih =>
    obtain ⟨ys, lt, keep⟩ := ih
    refine ⟨x :: ys, Nat.succ_lt_succ lt, ?_⟩
    intro w ne hw
    cases hw with
    | head => exact .head _
    | tail _ hm => exact .tail _ (keep w ne hm)

omit [DecidableEq V] in
private theorem images {v : V} {seen : List (Path r)} :
    some v ∈ seen.map (route G) ↔ ∃ p, p ∈ seen ∧ route G p = some v := by
  induction seen with
  | nil =>
    constructor
    · intro h; cases h
    · intro h; obtain ⟨_, hm, _⟩ := h; cases hm
  | cons p ps ih =>
    rw [List.map_cons]
    constructor
    · intro h
      rcases memberCases h with e | tail
      · exact ⟨p, .head _, e.symm⟩
      · obtain ⟨q, hq, eq⟩ := ih.mp tail
        exact ⟨q, .tail _ hq, eq⟩
    · intro h
      obtain ⟨q, hq, eq⟩ := h
      cases hq with
      | head => rw [eq]; exact .head _
      | tail _ hm => exact .tail _ (ih.mpr ⟨q, hm, eq⟩)

/- Compare one endpoint at a time without the generic list membership decider. -/
private theorem lookup (v : V) (xs : List (Option V)) : some v ∈ xs ∨ some v ∉ xs := by
  induction xs with
  | nil => exact .inr (fun h => nomatch h)
  | cons x xs ih =>
    by_cases e : some v = x
    · subst x
      exact .inl (.head _)
    · cases ih with
      | inl h => exact .inl (.tail _ h)
      | inr h => exact .inr (fun hm => (memberCases hm).elim e h)

private theorem newReply {q : Path r} {v : V} {seen : List (Path r)}
    (hq : route G q = some v) (fresh : some v ∉ seen.map (route G))
    (p : Path r) (hp : p ∈ seen) : probe G [p] q = 1 := by
  change read [route G p] (route G q) = 1
  rw [hq]
  apply ((replies [route G p]).2 v).2
  intro h
  have e := onlyMember h
  exact fresh (images.mpr ⟨p, hp, e.symm⟩)

/-- The hidden list is used only as a decreasing measure in the proof.
    A repeated endpoint shortens the queue. A new endpoint consumes a vertex,
    even if its port scan grows the queue or leads back to the same vertex. -/
private theorem finish (G : Network V r) (fuel : Nat)
    (left : List V) (size : left.length ≤ fuel) (seen : List (Path r))
    (remaining : ∀ v, some v ∉ seen.map (route G) → v ∈ left)
    (sep : Distinct G seen) (todo : List (Path r)) :
    ∃ final, Run G seen todo final ∧ Distinct G final := by
  induction fuel using Nat.strongRecOn generalizing left seen todo with
  | ind fuel outer =>
    induction todo with
    | nil => exact ⟨seen, .done, sep⟩
    | cons q todo shorter =>
      cases hq : route G q with
      | none =>
        have e : probe G [] q = 0 := by unfold probe; rw [hq]; rfl
        obtain ⟨final, steps, ok⟩ := shorter
        exact ⟨final, .absent e steps, ok⟩
      | some v =>
        rcases lookup v (seen.map (route G)) with old | old
        · obtain ⟨p, hp, he⟩ := images.mp old
          obtain ⟨final, steps, ok⟩ := shorter
          exact ⟨final, .known hp (same G p q v he hq) steps, ok⟩
        · have hv := remaining v old
          obtain ⟨rest, small, keep⟩ := shrink hv
          have lt : rest.length < fuel := Nat.lt_of_lt_of_le small size
          have rem : ∀ w, some w ∉ (q :: seen).map (route G) → w ∈ rest := by
            intro w hw
            have ne : w ≠ v := by
              intro e
              subst w
              rw [List.map_cons, hq] at hw
              exact hw (.head _)
            exact keep w ne (remaining w (fun h => hw (.tail _ h)))
          have sep' : Distinct G (q :: seen) := by
            rw [Distinct, hq]
            exact ⟨old, sep⟩
          obtain ⟨final, steps, ok⟩ := outer _ lt rest (Nat.le_refl _)
            (q :: seen) rem sep' (todo ++ children q (G.ports v).length)
          have e : probe G [] q = 1 := by
            change read [] (route G q) = 1
            rw [hq, read, mark]
            rfl
          exact ⟨final, .fresh e (newReply hq old) (scanPorts hq) steps, ok⟩

/-- Finite discovery with distinct representatives for any finite initial queue.
    No vertex count, degree or hidden identifier is supplied to the controller. -/
theorem terminates (G : Network V r) (vertices : List V) (finite : ∀ v, v ∈ vertices)
    (initial : List (Path r)) : ∃ final, Run G [] initial final ∧ Distinct G final :=
  finish G vertices.length vertices (Nat.le_refl _) [] (fun v _ => finite v) trivial initial

end FEP.Active
