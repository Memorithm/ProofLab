// One equality per lane. x/y/z are operands. w holds flags.
// A probe result 0..7 is a candidate, 8 means no mismatch, 9 requires CPU.
struct Question {
    lhs: vec4<u32>,
    rhs: vec4<u32>,
}
@group(0) @binding(0) var<storage, read> batch: array<Question>;
@group(0) @binding(1) var<storage, read_write> results: array<u32>;

fn combine(a: u32, b: u32, product: bool) -> vec2<u32> {
    if product {
        if a != 0u {
            if b > 0xffffffffu / a { return vec2<u32>(0u, 1u); }
        }
        return vec2<u32>(a * b, 0u);
    }
    if b > 0xffffffffu - a { return vec2<u32>(0u, 1u); }
    return vec2<u32>(a + b, 0u);
}

fn evaluate(e: vec4<u32>, n: u32) -> vec2<u32> {
    if (e.w & 32u) != 0u { return vec2<u32>(0u, 1u); }
    let a = select(e.x, n, (e.w & 1u) != 0u);
    let b = select(e.y, n, (e.w & 2u) != 0u);
    let c = select(e.z, n, (e.w & 4u) != 0u);
    let inner = combine(b, c, (e.w & 16u) != 0u);
    if inner.y != 0u { return inner; }
    return combine(a, inner.x, (e.w & 8u) != 0u);
}

@compute @workgroup_size(64)
fn probes(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = id.x;
    if i >= arrayLength(&batch) { return; }
    let q = batch[i];
    for (var n = 0u; n < 8u; n++) {
        let l = evaluate(q.lhs, n);
        let r = evaluate(q.rhs, n);
        if (l.y | r.y) != 0u {
            results[i] = 9u;
            return;
        }
        if l.x != r.x {
            results[i] = n;
            return;
        }
    }
    results[i] = 8u;
}
