import ProofLab.Corpus.Public.Definitions

theorem PL32.f01 : ∀ b : Bool, (!(!b)) = b := by
  decide

theorem PL32.f02 : ¬ (∀ b : Bool, (!b) = b) := by
  intro h
  have bad := h false
  revert bad
  decide

theorem PL32.f03 : ¬ (∀ x y : Fin 3, (x, y).1 = y) := by
  intro h
  have bad := h ⟨0, by decide⟩ ⟨2, by decide⟩
  revert bad
  decide

theorem PL32.f04 : ∀ x y : Fin 3, (x, y).swap.swap = (x, y) := by
  intro x y
  rfl

theorem PL32.f05 : ∀ b c : Bool, ((!b) = (!c)) → b = c := by
  decide

theorem PL32.f06 : ¬ (∀ b c : Bool, ((b && c) = false) → b = false) := by
  intro h
  have bad := h true false
  revert bad
  decide

theorem PL32.f07 : ¬ (∀ x y : Fin 4, (x.val % 2 = y.val % 2) → x = y) := by
  intro h
  have bad := h ⟨1, by decide⟩ ⟨3, by decide⟩
  revert bad
  decide

theorem PL32.f08 : ∀ x y : Fin 4, (x.val % 4 = y.val % 4) → x = y := by
  decide
