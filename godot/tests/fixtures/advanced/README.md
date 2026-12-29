# Independent synthetic v2 contract fixture

`python generate.py` deterministically generates the original solid-color PNGs,
rig and golden reference samples. The reference calculations use independent
2×3 affine matrix arithmetic and 16-step Bezier inversion, not either Godot's
player or Ply's Rust evaluator. The fixture tests visibility, attachment nulls,
tint, ordering, skin precedence and mixed weighted/unweighted vertex offsets.
