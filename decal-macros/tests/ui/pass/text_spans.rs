use decal::text;

fn main() {
    let name = String::from("DECAL");
    let label = &"DECAL";

    let _ = text!("DECAL");
    let _ = text!(name + "!", *label, label);
    let _ = text!((*label, { size: 5.0 }));
}
