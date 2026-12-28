use decal::prelude::*;

fn main() {
    let _ = decal! {
        Column {
            Text("method chain")
        }
          .background(None)
          .padding(32)
    };
}
