import ProofLab.FEP.Passive

namespace FEP.Active

/-- Optional list indexing by structural recursion, without propositional extensionality. -/
def port {α : Type} : List α → Nat → Option α
  | [], _ => none
  | a :: _, 0 => some a
  | _ :: xs, i+1 => port xs i

theorem beyond {α : Type} {xs : List α} {i : Nat} (h : xs.length ≤ i) :
    port xs i = none := by
  induction xs generalizing i with
  | nil => rfl
  | cons a xs ih =>
    cases i with
    | zero => exact False.elim (Nat.not_succ_le_zero _ h)
    | succ i => exact ih (Nat.le_of_succ_le_succ h)

theorem inside {α : Type} {xs : List α} {i : Nat} (h : i < xs.length) :
    ∃ a, port xs i = some a := by
  induction xs generalizing i with
  | nil => exact False.elim (Nat.not_lt_zero _ h)
  | cons a xs ih =>
    cases i with
    | zero => exact ⟨a, rfl⟩
    | succ i => exact ih (Nat.lt_of_succ_lt_succ h)

theorem portBound {α : Type} {xs : List α} {i : Nat} (h : port xs i = none) :
    xs.length ≤ i := by
  cases Nat.lt_or_ge i xs.length with
  | inl lt =>
    obtain ⟨_, e⟩ := inside lt
    rw [h] at e
    cases e
  | inr ge => exact ge

theorem memberCases {α : Type} {a b : α} {xs : List α} (h : a ∈ b :: xs) :
    a = b ∨ a ∈ xs := by
  cases h with
  | head => exact .inl rfl
  | tail _ hm => exact .inr hm

theorem onlyMember {α : Type} {a b : α} (h : a ∈ [b]) : a = b := by
  cases h with
  | head => rfl
  | tail _ hm => cases hm

/-- Only the experimenter-facing output numbers and port positions are public.
    A list gives each vertex a finite, ordered, gap-free set of ports. -/
structure Network (V : Type) (r : Nat) where
  output : Fin r → V
  ports : V → List V

inductive Path (r : Nat) where
  | root (i : Fin r)
  | next (p : Path r) (port : Nat)

variable {r : Nat} {V W : Type}

def route (G : Network V r) : Path r → Option V
  | .root i => some (G.output i)
  | .next p i => (route G p).bind fun v => (port (G.ports v) i)

section Register

variable [DecidableEq V]

/-- Writes are listed most recent first. Each trial starts from zero.
    Invalid writes and writes to other terminals leave the register unchanged. -/
def mark (v : V) : List (Option V) → Fin 4
  | [] => 0
  | t :: ts => if t = some v then star (mark v ts) 3 else mark v ts

theorem write (v : V) (ts : List (Option V)) : star (mark v ts) 3 = 3 := by
  induction ts with
  | nil => rw [mark]; decide
  | cons t ts ih =>
    rw [mark, ih]
    by_cases h : t = some v
    · rw [if_pos h]; rfl
    · rw [if_neg h]; exact ih

theorem hit (v : V) (ts : List (Option V)) (h : some v ∈ ts) : mark v ts = 3 := by
  induction ts with
  | nil => cases h
  | cons t ts ih =>
    rw [mark, write]
    by_cases e : t = some v
    · rw [if_pos e]
    · rw [if_neg e]
      cases h with
      | head => exact False.elim (e rfl)
      | tail _ hm => exact ih hm

theorem miss (v : V) (ts : List (Option V)) (h : some v ∉ ts) : mark v ts = 0 := by
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    have ne : t ≠ some v := by
      intro e
      subst t
      exact h (.head _)
    rw [mark, if_neg ne]
    exact ih (fun hm => h (.tail _ hm))

def read (ts : List (Option V)) : Option V → Fin 4
  | none => 0
  | some v => star (mark v ts) 1

/-- Exact specification of the three observable replies for any finite batch. -/
theorem replies (ts : List (Option V)) :
    read ts none = 0 ∧ ∀ v : V,
      (some v ∈ ts → read ts (some v) = 3) ∧ (some v ∉ ts → read ts (some v) = 1) := by
  refine ⟨rfl, fun v => ⟨?_, ?_⟩⟩
  · intro h
    rw [read, hit v ts h]
    rfl
  · intro h
    rw [read, miss v ts h]
    rfl

def probe (G : Network V r) (writes : List (Path r)) (q : Path r) : Fin 4 :=
  read (writes.map (route G)) (route G q)

theorem same (G : Network V r) (p q : Path r) (v : V)
    (hp : route G p = some v) (hq : route G q = some v) : probe G [p] q = 3 := by
  change read [route G p] (route G q) = 3
  rw [hp, hq]
  exact ((replies [some v]).2 v).1 (.head _)

theorem different (G : Network V r) (p q : Path r) (v w : V)
    (hp : route G p = some v) (hq : route G q = some w) (ne : v ≠ w) :
    probe G [p] q = 1 := by
  change read [route G p] (route G q) = 1
  rw [hp, hq]
  exact ((replies [some v]).2 w).2 (by
    intro h
    cases h with
    | head => exact ne rfl
    | tail _ hm => cases hm)

end Register

private def wires {k : Nat} (row : Fin k × Fin k) : List (Fin 8) :=
  [⟨row.1.val % 8, Nat.mod_lt _ (by decide)⟩, ⟨row.2.val % 8, Nat.mod_lt _ (by decide)⟩]

/-- Give the exact passive circuits a single access point at their output. -/
def instrument (C : Passive.Circuit) : Network (Fin 8) 1 where
  output _ := 7
  ports v := match v.val with
    | 4 => wires C.u
    | 5 => wires C.v
    | 6 => wires C.w
    | 7 => wires C.out
    | _ => []

/-- Write via ports 0,1 and read via 1,1. Only B routes both impulses to u. -/
theorem separate :
    let p : Path 1 := .next (.next (.root 0) 0) 1
    let q : Path 1 := .next (.next (.root 0) 1) 1
    probe (instrument Passive.A) [p] q = 1 ∧ probe (instrument Passive.B) [p] q = 3 := by
  decide

/-- The relation contains precisely the pairs reached by a common path. -/
def Paired (G : Network V r) (H : Network W r) (v : V) (w : W) : Prop :=
  ∃ p, route G p = some v ∧ route H p = some w

inductive Aligned (R : V → W → Prop) : Option V → Option W → Prop where
  | absent : Aligned R none none
  | present {v w} : R v w → Aligned R (some v) (some w)

/-- Bijection as a relation on reachable vertices. Coverage includes invalid paths. -/
structure AccessibleIso (G : Network V r) (H : Network W r) : Prop where
  coverage : ∀ p, Aligned (Paired G H) (route G p) (route H p)
  uniqueRight : ∀ v w w', Paired G H v w → Paired G H v w' → w = w'
  uniqueLeft : ∀ v v' w, Paired G H v w → Paired G H v' w → v = v'
  outputs : ∀ i, Paired G H (G.output i) (H.output i)
  ports : ∀ v w, Paired G H v w → ∀ i : Nat,
    Aligned (Paired G H) (port (G.ports v) i) (port (H.ports w) i)

variable [DecidableEq V] [DecidableEq W] {G : Network V r} {H : Network W r}

def Agree (G : Network V r) (H : Network W r) : Prop :=
  ∀ p q, probe G [p] q = probe H [p] q

theorem cover (h : Agree G H) (p : Path r) :
    Aligned (Paired G H) (route G p) (route H p) := by
  have e := h p p
  cases hg : route G p with
  | none =>
    cases hh : route H p with
    | none => exact .absent
    | some w =>
      rw [same H p p w hh hh] at e
      unfold probe at e
      rw [hg] at e
      exact False.elim ((by decide : (0 : Fin 4) ≠ 3) e)
  | some v =>
    cases hh : route H p with
    | none =>
      rw [same G p p v hg hg] at e
      unfold probe at e
      rw [hh] at e
      exact False.elim ((by decide : (3 : Fin 4) ≠ 0) e)
    | some w => exact .present ⟨p, hg, hh⟩

theorem unique (h : Agree G H) (v : V) (w w' : W)
    (a : Paired G H v w) (b : Paired G H v w') : w = w' := by
  obtain ⟨p, gp, hp⟩ := a
  obtain ⟨q, gq, hq⟩ := b
  by_cases e : w = w'
  · exact e
  · have eq := h p q
    rw [same G p q v gp gq, different H p q w w' hp hq e] at eq
    exact False.elim ((by decide : (3 : Fin 4) ≠ 1) eq)

/-- Identifiability from *all* one-write trials. No finite search is assumed here. -/
theorem identifiable (h : Agree G H) : AccessibleIso G H := by
  refine ⟨cover h, unique h, ?_, ?_, ?_⟩
  · intro v v' w a b
    obtain ⟨p, gp, hp⟩ := a
    obtain ⟨q, gq, hq⟩ := b
    exact unique (G := H) (H := G) (fun x y => (h x y).symm) w v v'
      ⟨p, hp, gp⟩ ⟨q, hq, gq⟩
  · intro i
    exact ⟨.root i, rfl, rfl⟩
  · intro v w a i
    obtain ⟨p, gp, hp⟩ := a
    have e := cover h (.next p i)
    rw [route, route, gp, hp] at e
    exact e

end FEP.Active
