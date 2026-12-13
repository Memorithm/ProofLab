import ProofLab.Corpus.Public.Definitions

theorem PL32.a01 : ∀ a b c : Fin 3, (a + b) + c = a + (b + c) := by
  decide

theorem PL32.a02 : ¬ (∀ a : Fin 3, a + a = a) := by
  intro h
  have bad := h 1
  revert bad
  decide

theorem PL32.a03 : ¬ (∀ a b : Fin 4, (a * b = 0) → a = 0 ∨ b = 0) := by
  intro h
  have bad := h 2 2
  revert bad
  decide

theorem PL32.a04 : ∀ a b : Fin 3, (a * b = 0) → a = 0 ∨ b = 0 := by
  decide

theorem PL32.a05 : ∀ a b c : Fin 3, a * (b + c) = a * b + a * c := by
  decide

theorem PL32.a06 : ¬ (∀ a b c : Fin 3, a + b * c = (a + b) * (a + c)) := by
  intro h
  have bad := h 1 1 1
  revert bad
  decide

theorem PL32.a07 : ¬ (∀ a b c : Fin 4, (a ≠ 0) → (a * b = a * c) → b = c) := by
  intro h
  have bad := h 2 1 3
  revert bad
  decide

theorem PL32.a08 : ∀ a b c : Fin 3, (a ≠ 0) → (a * b = a * c) → b = c := by
  decide
