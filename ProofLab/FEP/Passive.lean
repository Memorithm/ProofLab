import ProofLab.FEP.Phase

namespace FEP

/- Lean's standard Fin literals import propext.
   Keep the same modular arithmetic. -/
scoped instance (priority := high) {n k : Nat} : OfNat (Fin (Nat.succ n)) k :=
  ⟨⟨k % (n+1), Nat.mod_lt _ (Nat.succ_pos n)⟩⟩

/-- Keep the phase computed by the original law, including at intermediate gates. -/
def star (a b : Fin 4) : Fin 4 :=
  ⟨phase a b, by unfold phase; exact Nat.mod_lt _ (by decide)⟩

namespace Passive

/-- Inputs 0..3 are a,b,c,d. Each row introduces one more wire, numbered 4..7.
    A gate can only refer to wires already available. -/
structure Circuit where
  u : Fin 4 × Fin 4
  v : Fin 5 × Fin 5
  w : Fin 6 × Fin 6
  out : Fin 7 × Fin 7

def A : Circuit := ⟨(0, 2), (1, 2), (4, 5), (3, 6)⟩
def B : Circuit := ⟨(0, 2), (3, 4), (1, 4), (5, 6)⟩

variable {α : Type} {n : Nat}

def push (xs : Fin n → α) (x : α) (i : Fin (n+1)) : α :=
  if h : i.val < n then xs ⟨i.val, h⟩ else x

def gate (op : α → α → α) (xs : Fin n → α) (row : Fin n × Fin n) : α :=
  op (xs row.1) (xs row.2)

def eval (C : Circuit) (op : α → α → α) (a b c d : α) : α :=
  let inputs : Fin 4 → α := fun i =>
    match i.val with | 0 => a | 1 => b | 2 => c | _ => d
  let us := push inputs (gate op inputs C.u)
  let vs := push us (gate op us C.v)
  let ws := push vs (gate op vs C.w)
  gate op ws C.out

def usesWire (row : Fin n × Fin n) (wire : Nat) : Bool :=
  row.1.val == wire || row.2.val == wire

/-- Source and target are gate indices, not input wires. Ignore port order here. -/
def feeds (C : Circuit) (source target : Fin 4) : Bool :=
  let wire := source.val + 4
  match target.val with
  | 0 => usesWire C.u wire
  | 1 => usesWire C.v wire
  | 2 => usesWire C.w wire
  | _ => usesWire C.out wire

theorem singleConsumer :
    ∀ x y z : Fin 4, feeds A x y = true → feeds A x z = true → y = z := by
  decide

/-- Even an injective edge-preserving map from the gates of B to A is impossible. -/
theorem noRenaming (f : Fin 4 → Fin 4)
    (inj : ∀ i j, f i = f j → i = j)
    (edges : ∀ i j, feeds B i j = true → feeds A (f i) (f j) = true) : False := by
  have h := singleConsumer (f 0) (f 1) (f 2) (edges 0 1 rfl) (edges 0 2 rfl)
  exact (by decide : (1 : Fin 4) ≠ 2) (inj 1 2 h)

theorem bits : ∀ a b c d : Bool, eval A (· && ·) a b c d = eval B (· && ·) a b c d := by
  decide

theorem collapse : ∀ a b c : Fin 4, star (star a c) (star b c) = star a c := by
  decide

theorem phases (a b c d : Fin 4) : eval A star a b c d = eval B star a b c d := by
  change star d (star (star a c) (star b c)) =
    star (star d (star a c)) (star b (star a c))
  rw [collapse a b c, collapse d b (star a c)]

abbrev Signal := Bool × Fin 4
structure Query where
  a : Signal
  b : Signal
  c : Signal
  d : Signal

def observe (C : Circuit) (q : Query) : Signal :=
  (eval C (· && ·) q.a.1 q.b.1 q.c.1 q.d.1, eval C star q.a.2 q.b.2 q.c.2 q.d.2)

theorem passive (q : Query) : observe A q = observe B q := by
  unfold observe
  rw [bits, phases]

/-- The most recent response comes first. The same strategy may depend on all prior responses. -/
def history (C : Circuit) (choose : List Signal → Query) : Nat → List Signal
  | 0 => []
  | k+1 =>
    let h := history C choose k
    observe C (choose h) :: h

theorem adaptive (choose : List Signal → Query) (k : Nat) :
    history A choose k = history B choose k := by
  induction k with
  | zero => rfl
  | succ k ih =>
    change observe A (choose (history A choose k)) :: history A choose k =
      observe B (choose (history B choose k)) :: history B choose k
    rw [ih, passive]

end Passive
end FEP
