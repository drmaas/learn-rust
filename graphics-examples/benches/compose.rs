use criterion::{black_box, criterion_group, criterion_main, Criterion};

use graphics_examples::{compose_tiles, Raster, TileWindow};

fn tile_window() -> TileWindow {
    TileWindow {
        zoom: 5,
        origin_x: 0,
        origin_y: 0,
        span_x: 2,
        span_y: 2,
    }
}

fn solid_tiles() -> Vec<Option<Raster>> {
    vec![
        Some(Raster::filled(128, 128, [20, 30, 40, 255]).unwrap()),
        Some(Raster::filled(128, 128, [50, 60, 70, 255]).unwrap()),
        Some(Raster::filled(128, 128, [80, 90, 100, 255]).unwrap()),
        Some(Raster::filled(128, 128, [110, 120, 130, 255]).unwrap()),
    ]
}

fn benchmark_compose(criterion: &mut Criterion) {
    let window = tile_window();
    let tiles = solid_tiles();
    criterion.bench_function("compose 2x2 tiles at 128px", |bencher| {
        bencher.iter(|| {
            compose_tiles(
                black_box(&window),
                black_box(128),
                black_box(&tiles),
                black_box([0, 0, 0, 255]),
            )
            .unwrap()
        });
    });
}

criterion_group!(benches, benchmark_compose);
criterion_main!(benches);
