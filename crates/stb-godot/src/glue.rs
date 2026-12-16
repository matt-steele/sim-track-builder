//! Conversions between Godot's types and the session's. Like `lib.rs` this only
//! runs inside Godot, so the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;
use serde_json::Value;
use stb_core::editor::{Control, FieldInfo};
use stb_core::handle::Ray;
use stb_core::math::Vec3;

use crate::session::EndMarker;

/// A `GDScript` index as a Rust one; negative numbers become an index no list has.
pub fn index(i: i64) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

/// An optional index as `GDScript` convention: -1 for none.
pub fn to_gd_index(i: Option<usize>) -> i64 {
    i.and_then(|i| i64::try_from(i).ok()).unwrap_or(-1)
}

/// An empty string for success, else the reason, as the UI's edit calls return.
pub fn outcome(result: Result<(), String>) -> GString {
    match result {
        Ok(()) => GString::new(),
        Err(message) => GString::from(&message),
    }
}

/// A Godot value as JSON: nil, bools, numbers and strings; anything else is refused.
pub fn to_json(value: &Variant) -> Result<Value, String> {
    match value.get_type() {
        VariantType::NIL => Ok(Value::Null),
        VariantType::BOOL => Ok(Value::Bool(value.to::<bool>())),
        VariantType::INT => Ok(Value::from(value.to::<i64>())),
        VariantType::FLOAT => serde_json::Number::from_f64(value.to::<f64>())
            .map(Value::Number)
            .ok_or_else(|| "the value must be a number".to_owned()),
        VariantType::STRING | VariantType::STRING_NAME => {
            Ok(Value::from(value.to::<GString>().to_string()))
        }
        other => Err(format!("unsupported value type {other:?}")),
    }
}

/// JSON as a Godot value (fields hold only strings, numbers and nil).
fn to_variant(value: &Value) -> Variant {
    match value {
        Value::Bool(b) => b.to_variant(),
        Value::Number(n) => n.as_f64().unwrap_or_default().to_variant(),
        Value::String(s) => GString::from(s.as_str()).to_variant(),
        _ => Variant::nil(),
    }
}

/// One field as `{name, label, type, value, ...}`: `type` is `choice` (with `options`
/// as `[{value, label}]`) or `slider` (with `min`, `max`, `step`, `unit`, `start_label`, `end_label`, and
/// `open_ended` when a value past `max` may be typed, `log_scale` when the slider moves by ratio).
pub fn field_dict(field: &FieldInfo) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("name", field.name);
    d.set("label", field.label);
    d.set("value", &to_variant(&field.value));
    match field.control {
        Control::Choice(options) => {
            d.set("type", "choice");
            let mut list = VarArray::new();
            for (value, label) in options {
                let mut option = VarDictionary::new();
                option.set("value", *value);
                option.set("label", *label);
                list.push(&option.to_variant());
            }
            d.set("options", &list);
        }
        Control::Slider {
            min,
            max,
            step,
            unit,
            ends,
        } => {
            d.set("type", "slider");
            d.set("min", min);
            d.set("max", max);
            d.set("step", step);
            d.set("unit", unit);
            d.set("start_label", ends.0);
            d.set("end_label", ends.1);
            d.set("open_ended", field.open_ended());
            d.set("log_scale", field.log_scale());
        }
    }
    d
}

/// Field descriptions as an array of field dictionaries (see [`field_dict`]).
pub fn field_list(fields: &[FieldInfo]) -> VarArray {
    let mut list = VarArray::new();
    for field in fields {
        list.push(&field_dict(field).to_variant());
    }
    list
}

/// An `{id, error}` reply for an edit that makes something: its id on success, else
/// an empty id and the reason.
pub fn made(result: Result<String, String>) -> VarDictionary {
    let (id, error) = match result {
        Ok(id) => (id, String::new()),
        Err(error) => (String::new(), error),
    };
    let mut d = VarDictionary::new();
    d.set("id", &GString::from(&id));
    d.set("error", &GString::from(&error));
    d
}

/// Map points as a packed array.
pub fn points(list: Vec<[f32; 2]>) -> PackedVector2Array {
    list.into_iter().map(|[x, y]| Vector2::new(x, y)).collect()
}

/// An image as `{width, height, rgba}` (8 bits a channel).
pub fn image_dict(image: &stb_core::texture::Image) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("width", i64::from(image.width()));
    d.set("height", i64::from(image.height()));
    d.set("rgba", &PackedByteArray::from(image.rgba()));
    d
}

/// An open end as `{at, outward}`.
pub fn end_dict(end: EndMarker) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("at", Vector2::new(end.at[0], end.at[1]));
    d.set("outward", Vector2::new(end.outward[0], end.outward[1]));
    d
}

/// A Godot vector as a core one.
pub fn from_vector3(g: Vector3) -> Vec3 {
    Vec3::new(f64::from(g.x), f64::from(g.y), f64::from(g.z))
}

/// A core vector as a Godot one.
pub fn to_vector3(v: Vec3) -> Vector3 {
    let p = v.to_f32();
    Vector3::new(p[0], p[1], p[2])
}

/// A camera ray from Godot vectors.
pub fn ray(origin: Vector3, direction: Vector3) -> Ray {
    Ray::new(from_vector3(origin), from_vector3(direction))
}
