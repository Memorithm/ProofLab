import ProofLab.FEP.Phase
theorem fepSame : ∀ a b : Fin 4, a.val % 2 = b.val % 2 → FEP.phase a b = a.val := by
  decide
