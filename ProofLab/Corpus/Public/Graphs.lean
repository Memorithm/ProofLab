import ProofLab.Corpus.Public.Definitions

theorem PL32.g01 : ¬ (∀ u v : Fin 4, (PL32.path u v = true) → PL32.path v u = true) := by
  intro h
  have bad := h ⟨1, by decide⟩ ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.g02 : ∀ u v : Fin 4, (PL32.path u v = true) → u.val < v.val := by
  decide

theorem PL32.g03 : ∀ u v w : Fin 3, (PL32.cycle u v = true) → (PL32.cycle v w = true) → PL32.cycle w u = true := by
  decide

theorem PL32.g04 : ¬ (∀ u v w : Fin 3, (PL32.cycle u v = true) → (PL32.cycle v w = true) → PL32.cycle u w = true) := by
  intro h
  have bad := h ⟨0, by decide⟩ ⟨1, by decide⟩ ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.g05 : ∀ u v : Fin 4, (PL32.star u v = true) → PL32.star v u = true := by
  decide

theorem PL32.g06 : ¬ (∀ u v : Fin 4, (u ≠ v) → PL32.star u v = true) := by
  intro h
  have bad := h ⟨1, by decide⟩ ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.g07 : ¬ (∀ u : Fin 3, PL32.clique u u = true) := by
  intro h
  have bad := h ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.g08 : ∀ u v : Fin 3, (u ≠ v) → PL32.clique u v = true := by
  decide
