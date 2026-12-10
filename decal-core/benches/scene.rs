use crate::utils::setup_engine;
use criterion::Criterion;
use decal::prelude::*;
use std::hint::black_box;

fn stat(value: &str, label: &str) -> Scene {
    decal! {
        Column {
            Text(value).font_size(24.0)
            Text(label).font_size(12.0)
        }
            .gap(4)
            .padding(8)
            .background(rgb(0xfefefe))
            .corner_radius(6)
    }
}

fn card() -> Scene {
    decal! {
        Column {
            Text("decal").font_size(32.0).font_weight(FontWeight::Bold)
            Text("Declarative DSL for describing scenes and rendering them to SVG or PNG")
                .font_size(16.0)
            Row {
                Scene(stat("99", "Contributors"))
                Scene(stat("99", "Issues"))
                Scene(stat("99", "Discussions"))
                Scene(stat("99", "Stars"))
                Scene(stat("99", "Forks"))
            }
                .gap(12)
        }
            .size((1200, 630))
            .padding(64)
            .gap(24)
            .background(rgb(0xffffff))
    }
}

// build a new scene for every render

pub(crate) fn bench(c: &mut Criterion) {
    let mut engine = setup_engine();
    let mut group = c.benchmark_group("standalone_scene");

    group.bench_function("build_scene", |b| b.iter(|| black_box(card())));

    group.bench_function("vectorize_scene", |b| {
        b.iter(|| {
            let mut scene = card();
            black_box(
                engine
                    .vectorize(&mut scene, &VectorizeOptions::default())
                    .unwrap(),
            );
        })
    });

    group.bench_function("rasterize_scene", |b| {
        b.iter(|| {
            let mut scene = card();
            black_box(
                engine
                    .rasterize(&mut scene, &RasterizeOptions::default())
                    .unwrap(),
            );
        })
    });

    group.finish();
}
