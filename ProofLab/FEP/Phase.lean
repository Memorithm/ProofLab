/- FEP 6.0, modulus 4. A negative step is represented by 3 modulo 4.
   No parity selector or table of outputs occurs in this definition. -/
namespace FEP

def phase (a b : Fin 4) : Nat :=
  let d := (b.val + 4 - a.val) % 4
  let step := if d = 1 then 1 else if d = 3 then 3 else 0
  (a.val + step) % 4

end FEP
