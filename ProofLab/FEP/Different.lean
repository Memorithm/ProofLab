import ProofLab.FEP.Phase
theorem fepDifferent : ∀ a b : Fin 4, a.val % 2 ≠ b.val % 2 → FEP.phase a b = b.val := by
  decide
