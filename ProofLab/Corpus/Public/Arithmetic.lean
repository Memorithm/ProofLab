import ProofLab.Corpus.Public.Definitions

theorem PL32.n01 : ∀ n : Nat, n < Nat.succ n := by
  exact Nat.lt_succ_self

theorem PL32.n02 : ¬ (∀ a b : Nat, (a ≤ b) → Nat.succ a ≤ b) := by
  intro h
  have bad := h 2 2
  revert bad
  decide

theorem PL32.n03 : ∀ a b : Nat, (a + 2 = b + 2) → a = b := by
  intro a b h
  exact Nat.succ.inj (Nat.succ.inj h)

theorem PL32.n04 : ¬ (∀ a b : Nat, (a / 2 = b / 2) → a = b) := by
  intro h
  have bad := h 2 3
  revert bad
  decide

theorem PL32.n05 : ¬ (∀ a b : Nat, (a - b) + b = a) := by
  intro h
  have bad := h 1 3
  revert bad
  decide

theorem PL32.n06 : ∀ a b : Nat, (a + b) - b = a := by
  intro a b
  induction b with
  | zero => rfl
  | succ b ih => exact (Nat.succ_sub_succ_eq_sub (a + b) b).trans ih

theorem PL32.n07 : ∀ a b : Nat, a + b = b + a := by
  exact Nat.add_comm

theorem PL32.n08 : ¬ (∀ a b : Nat, a + b ≤ a) := by
  intro h
  have bad := h 2 1
  revert bad
  decide
