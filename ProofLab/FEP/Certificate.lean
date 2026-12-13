import ProofLab.FEP.Active

namespace FEP.Active

variable {V : Type} {r n : Nat} [DecidableEq V]
variable {G : Network V r} {H : Network (Fin n) r} {rep : Fin n → Path r}

/-- A finite checklist. The candidate H and its representatives are public.
    Every reference to the hidden network G is through the probe interface. -/
structure Certificate (G : Network V r) (H : Network (Fin n) r)
    (rep : Fin n → Path r) : Prop where
  reached : ∀ w, route H (rep w) = some w
  distinct : ∀ w w', probe G [rep w] (rep w') = 3 → w = w'
  roots : ∀ i, probe G [rep (H.output i)] (.root i) = 3
  edges : ∀ w, ∀ i : Fin ((H.ports w).length + 1),
    match (H.ports w)[i.val]? with
    | none => probe G [] (.next (rep w) i.val) = 0
    | some u => probe G [rep u] (.next (rep w) i.val) = 3

theorem decode {p q : Path r} (h : probe G [p] q = 3) :
    ∃ v, route G p = some v ∧ route G q = some v := by
  change read [route G p] (route G q) = 3 at h
  cases hq : route G q with
  | none =>
    rw [hq] at h
    exact False.elim ((by decide : (0 : Fin 4) ≠ 3) h)
  | some v =>
    refine ⟨v, ?_, rfl⟩
    rw [hq] at h
    by_cases e : route G p = some v
    · exact e
    · have hm : some v ∉ [route G p] := by
        intro a
        have eq := List.mem_singleton.mp a
        exact e eq.symm
      have m := ((replies [route G p]).2 v).2 hm
      exact False.elim ((by decide : (1 : Fin 4) ≠ 3) (m.symm.trans h))

theorem invalid {q : Path r} (h : probe G [] q = 0) : route G q = none := by
  change read [] (route G q) = 0 at h
  cases e : route G q with
  | none => rfl
  | some v =>
    rw [e, read, mark] at h
    exact False.elim ((by decide : (1 : Fin 4) ≠ 0) h)

def Represents (G : Network V r) (rep : Fin n → Path r) (v : V) (w : Fin n) : Prop :=
  route G (rep w) = some v

/-- Checking exactly the first missing port suffices because the ports form a list. -/
theorem row (c : Certificate G H rep) (v : V) (w : Fin n) (hv : Represents G rep v w)
    (i : Nat) : Aligned (Represents G rep) (G.ports v)[i]? (H.ports w)[i]? := by
  unfold Represents at hv
  have step (j : Nat) : route G (.next (rep w) j) = (G.ports v)[j]? := by
    rw [route, hv]
    rfl
  by_cases le : i ≤ (H.ports w).length
  · have check := c.edges w ⟨i, Nat.lt_succ_of_le le⟩
    cases e : (H.ports w)[i]? with
    | none =>
      rw [e] at check
      have a := invalid check
      rw [step] at a
      rw [a]
      exact .absent
    | some u =>
      rw [e] at check
      obtain ⟨x, hx, ex⟩ := decode check
      rw [step] at ex
      rw [ex]
      exact .present hx
  · have lt := Nat.lt_of_not_ge le
    have check := c.edges w ⟨(H.ports w).length, Nat.lt_succ_self _⟩
    have last : (H.ports w)[(H.ports w).length]? = none :=
      List.getElem?_eq_none (Nat.le_refl _)
    rw [last] at check
    have a := invalid check
    rw [step] at a
    have bound := List.getElem?_eq_none_iff.mp a
    rw [List.getElem?_eq_none (Nat.le_trans bound (Nat.le_of_lt lt)),
        List.getElem?_eq_none (Nat.le_of_lt lt)]
    exact .absent

theorem invariant (c : Certificate G H rep) (p : Path r) :
    Aligned (Represents G rep) (route G p) (route H p) := by
  induction p with
  | root i =>
    obtain ⟨v, hv, e⟩ := decode (c.roots i)
    rw [e]
    exact .present hv
  | next p i ih =>
    rw [route, route]
    generalize route G p = x at ih ⊢
    generalize route H p = y at ih ⊢
    cases ih with
    | absent => exact .absent
    | present h => exact row c _ _ h i

theorem representsOfPair (c : Certificate G H rep) {v : V} {w : Fin n}
    (a : Paired G H v w) : Represents G rep v w := by
  obtain ⟨p, gp, hp⟩ := a
  have e := invariant c p
  rw [gp, hp] at e
  cases e with
  | present h => exact h

theorem certified (c : Certificate G H rep) : AccessibleIso G H := by
  have coverage (p : Path r) : Aligned (Paired G H) (route G p) (route H p) := by
    have a := invariant c p
    generalize route G p = x at a ⊢
    generalize route H p = y at a ⊢
    cases a with
    | absent => exact .absent
    | @present v w h => exact .present ⟨rep w, h, c.reached w⟩
  refine ⟨coverage, ?_, ?_, ?_, ?_⟩
  · intro v w w' a b
    exact c.distinct w w' (same G _ _ v (representsOfPair c a) (representsOfPair c b))
  · intro v v' w a b
    have x : route G (rep w) = some v := representsOfPair c a
    have y : route G (rep w) = some v' := representsOfPair c b
    exact Option.some.inj (x.symm.trans y)
  · intro i
    exact ⟨.root i, rfl, rfl⟩
  · intro v w a i
    obtain ⟨p, gp, hp⟩ := a
    have e := coverage (.next p i)
    rw [route, route, gp, hp] at e
    exact e

end FEP.Active
