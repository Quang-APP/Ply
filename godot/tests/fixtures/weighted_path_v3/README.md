Original Ply technical fixture. No external character or runtime code.
Generate using the native Rust implementation:
```
cargo run --no-default-features --example weighted_path_study -- /tmp/weighted.ply
cargo run --no-default-features --example export_constraints -- /tmp/weighted.ply /tmp/weighted-runtime
```
Anchor A/B share setup position; controls use 100/0, 75/25, 25/75, 0/100
influences. Anchor B moves vertically during a 2s clip. The 13 golden
poses use actual Rust export/evaluation; Godot also rejects zero-sum and
feedback weights, and a live control overrides the independent endpoint.
