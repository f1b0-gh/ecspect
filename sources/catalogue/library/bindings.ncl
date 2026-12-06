# Native bindings derived directly from the independent ECS reference and Nickel policy.
# Policy admission and declaring objects are checked separately by Rust.
let c = import "native-compatibility.ncl" in
let ecs = import "../../reference/ecs/9.5.0.ncl" in
let policy = import "../policies/user-context.ncl" in
let types = std.record.map (fun _ field => field.kind) ecs.fields in
let approved = policy.approved_native_fields in
let b = policy.bindings in
{
 actor = b.actor | {native_id | c.role_field_of_type types approved "actor" "keyword", native_name | c.role_field_of_type types approved "actor" "keyword", ..},
 target = b.target | {native_id | c.role_field_of_type types approved "target" "keyword", native_name | c.role_field_of_type types approved "target" "keyword", ..},
 effective = b.effective | {native_id | c.role_field_of_type types approved "effective" "keyword", native_name | c.role_field_of_type types approved "effective" "keyword", ..},
}
