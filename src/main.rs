use polars::prelude::*;
use plotters::prelude::*;
mod rdp;
use crate::rdp::douglas_peucker;

fn draw(df: &DataFrame, out: &str) -> PolarsResult<()> {
    let lon = df.column("gnss_position_longitude_deg")?.f64()?;
    let lat = df.column("gnss_position_latitude_deg")?.f64()?;

    // Compute bounds (clip to valid ranges to avoid odd outliers)
    let (mut min_lon, mut max_lon) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_lat, mut max_lat) = (f64::INFINITY, f64::NEG_INFINITY);
    for (x, y) in lon.into_no_null_iter().zip(lat.into_no_null_iter()) {
        if (-180.0..=180.0).contains(&x) && (-90.0..=90.0).contains(&y) {
            if x < min_lon { min_lon = x; }
            if x > max_lon { max_lon = x; }
            if y < min_lat { min_lat = y; }
            if y > max_lat { max_lat = y; }
        }
    }

    // Add padding to ensure edge points are visible
    let pad_x = (max_lon - min_lon).max(1e-6) * 0.02;
    let pad_y = (max_lat - min_lat).max(1e-6) * 0.02;
    let x_range = (min_lon - pad_x)..(max_lon + pad_x);
    let y_range = (min_lat - pad_y)..(max_lat + pad_y);

    // Draw to SVG
    let root = SVGBackend::new(out, (1000, 700)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .build_cartesian_2d(x_range.clone(), y_range.clone())
        .unwrap();

    chart.configure_mesh()
        .light_line_style(&TRANSPARENT)
        .draw()
        .unwrap();

    // Re-borrow columns for iteration
    let lon = df.column("gnss_position_longitude_deg")?.f64()?.into_no_null_iter();
    let lat = df.column("gnss_position_latitude_deg")?.f64()?.into_no_null_iter();

    // Draw points
    chart.draw_series(
        lon.zip(lat).filter_map(|(x, y)| {
            if x_range.contains(&x) && y_range.contains(&y) {
                Some(Circle::new((x, y), 1, BLACK.mix(0.8).filled()))
            } else {
                None
            }
        })
    ).unwrap();

    root.present().unwrap();
    Ok(())
}

fn main() -> PolarsResult<()> {
    let df = LazyFrame::scan_parquet("lysaker.parquet", ScanArgsParquet::default())?
        .filter(col("gnss_position_longitude_deg").is_not_null()
            .and(col("gnss_position_latitude_deg").is_not_null()))
        .collect()?;
    
    // run douglas-peucker on dataset
    let points: Vec<(f64, f64)> = df
        .column("gnss_position_longitude_deg")?.f64()?
        .into_no_null_iter()
        .zip(df.column("gnss_position_latitude_deg")?.f64()?.into_no_null_iter())
        .collect();

    let simplified = douglas_peucker(&points, 1.);

    // Create a new DataFrame from the simplified points
    let simplified_df = DataFrame::new(vec![
        Series::new("gnss_position_longitude_deg", simplified.iter().map(|(x, _)| *x)),
        Series::new("gnss_position_latitude_deg", simplified.iter().map(|(_, y)| *y)),
    ])?;

    draw(&simplified_df, "gps_scatter.svg")
}

// fn main() {
//     // https://rosettacode.org/wiki/Ramer-Douglas-Peucker_line_simplification
//     let pts = vec![(0.,0.), (1.,0.1), (2.,-0.1), (3.,5.), (4.,6.), (5.,7.), (6.,8.1), (7.,9.), (8.,9.), (9.,9.)];
//     let simplified = douglas_peucker(&pts, 1.);
//     println!("{:?}", simplified);
// }