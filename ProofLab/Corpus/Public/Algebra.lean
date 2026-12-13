import ProofLab.Corpus.Public.Definitions

theorem PL32.a01 : ∀ a b c : Fin 3, (a + b) + c = a + (b + c) := by
  decide

theorem PL32.a02 : ¬ (∀ a : Fin 3, a + a = a) := by
  intro h
  have bad := h ⟨1, by decide⟩
  revert bad
  decide

theorem PL32.a03 : ¬ (∀ a b : Fin 4, ((a * b).val = 0) → a.val = 0 ∨ b.val = 0) := by
  intro h
  have bad := h ⟨2, by decide⟩ ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.a04 : ∀ a b : Fin 3, ((a * b).val = 0) → a.val = 0 ∨ b.val = 0 := by
  decide

theorem PL32.a05 : ∀ a b c : Fin 3, a * (b + c) = a * b + a * c := by
  decide

theorem PL32.a06 : ¬ (∀ a b c : Fin 3, a + b * c = (a + b) * (a + c)) := by
  intro h
  have bad := h ⟨1, by decide⟩ ⟨1, by decide⟩ ⟨1, by decide⟩
  revert bad
  decide

theorem PL32.a07 : ¬ (∀ a b c : Fin 4, (a.val ≠ 0) → (a * b = a * c) → b = c) := by
  intro h
  have bad := h ⟨2, by decide⟩ ⟨1, by decide⟩ ⟨3, by decide⟩
  revert bad
  decide

theorem PL32.a08 : ∀ a b c : Fin 3, (a.val ≠ 0) → (a * b = a * c) → b = c := by
  decide
