# Composition only: Rust independently admits each exact owner and ECS source.
# The target remains an ECSpect extension, never a native ECS field.
let ecs = import "../../reference/ecs/9.5.0.ncl" in
fun target source =>
  let native = std.record.get source ecs.fields in {
    path = target,
    type = native.kind,
    allowed_values = native.values,
    ecs_reuse = source,
  }
