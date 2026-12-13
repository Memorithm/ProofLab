/- Public inputs only. The vertex labels are part of each graph. -/
namespace PL32

def path (u v : Fin 4) : Bool := decide (u.val + 1 = v.val)

def cycle (u v : Fin 3) : Bool := decide ((u.val + 1) % 3 = v.val)

def star (u v : Fin 4) : Bool :=
  decide (u ≠ v ∧ (u.val = 0 ∨ v.val = 0))

def clique (u v : Fin 3) : Bool := decide (u ≠ v)

end PL32
