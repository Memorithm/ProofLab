import ProofLab.Corpus.Public.Definitions

theorem PL32.l01 : ¬ (∀ P Q : Prop, (P ∨ Q) → P ∧ Q) := by
  intro h
  have bad := h True False
  revert bad
  decide

theorem PL32.l02 : ∀ P Q : Prop, (P ∧ Q) → Q ∧ P := by
  intro P Q h
  exact ⟨h.right, h.left⟩

theorem PL32.l03 : ∀ P Q R : Prop, (P → Q) → (Q → R) → (P) → R := by
  intro P Q R f g h
  exact g (f h)

theorem PL32.l04 : ¬ (∀ P Q R : Prop, (P → Q) → (R → Q) → (P) → R) := by
  intro h
  have bad := h True True False
  revert bad
  decide

theorem PL32.l05 : ¬ (∀ P Q : Prop, (¬ (P ∧ Q)) → ¬ P ∧ ¬ Q) := by
  intro h
  have bad := h False True
  revert bad
  decide

theorem PL32.l06 : ∀ P Q : Prop, (¬ (P ∨ Q)) → ¬ P ∧ ¬ Q := by
  intro P Q h
  exact ⟨fun p => h (.inl p), fun q => h (.inr q)⟩

theorem PL32.l07 : ¬ (∀ P Q : Prop, (P → Q) → (Q) → P) := by
  intro h
  have bad := h False True
  revert bad
  decide

theorem PL32.l08 : ∀ P Q : Prop, (P → Q) → (¬ Q) → ¬ P := by
  intro P Q f h p
  exact h (f p)
