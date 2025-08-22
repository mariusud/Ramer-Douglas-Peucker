use polars::prelude::*;
use plotters::prelude::*;
mod rdp;
use crate::rdp::douglas_peucker;

fn draw(df: &DataFrame, out: &str, epsilon: f64) -> PolarsResult<()> {
    // ---- Bounds pass
    let lon_ca = df.column("gnss_position_longitude_deg")?.f64()?;
    let lat_ca = df.column("gnss_position_latitude_deg")?.f64()?;

    let (mut min_lon, mut max_lon) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut min_lat, mut max_lat) = (f64::INFINITY, f64::NEG_INFINITY);
    for (x, y) in lon_ca.into_no_null_iter().zip(lat_ca.into_no_null_iter()) {
        if (-180.0..=180.0).contains(&x) && (-90.0..=90.0).contains(&y) {
            if x < min_lon { min_lon = x; }
            if x > max_lon { max_lon = x; }
            if y < min_lat { min_lat = y; }
            if y > max_lat { max_lat = y; }
        }
    }

    // pad a bit
    let pad_x = (max_lon - min_lon).max(1e-6) * 0.02;
    let pad_y = (max_lat - min_lat).max(1e-6) * 0.02;
    let x_range = (min_lon - pad_x)..(max_lon + pad_x);
    let y_range = (min_lat - pad_y)..(max_lat + pad_y);

    // ---- Collect raw points (in order, filtering invalids)
    let lon_it = df.column("gnss_position_longitude_deg")?.f64()?.into_no_null_iter();
    let lat_it = df.column("gnss_position_latitude_deg")?.f64()?.into_no_null_iter();
    let pts: Vec<(f64, f64)> = lon_it
        .zip(lat_it)
        .filter_map(|(x, y)| {
            if (-180.0..=180.0).contains(&x) && (-90.0..=90.0).contains(&y) {
                Some((x, y))
            } else { None }
        })
        .collect();

    // ---- Simplify (epsilon is in *degrees* here)
    let simplified = douglas_peucker(&pts, epsilon);

    // ---- Counts for caption
    let raw_n = pts.len();
    let simp_n = simplified.len();
    let reduction = if raw_n > 0 {
        100.0 * (1.0 - (simp_n as f64 / raw_n as f64))
    } else { 0.0 };

    // ---- Draw to SVG
    let root = SVGBackend::new(out, (1000, 700)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let caption = format!(
        "Raw: {raw_n} points,         Douglas_Peucker: {simp_n} points",
    );

    let mut chart = ChartBuilder::on(&root)
        .caption(caption, ("sans-serif", 18).into_font())
        .margin(20)
        .build_cartesian_2d(x_range.clone(), y_range.clone())
        .unwrap();

    chart.configure_mesh()
        .light_line_style(&TRANSPARENT)
        .draw()
        .unwrap();

    // ---- Raw samples as dots (black)
    chart.draw_series(
        pts.iter().filter_map(|&(x, y)| {
            if x_range.contains(&x) && y_range.contains(&y) {
                Some(Circle::new((x, y), 1, BLACK.mix(0.6).filled()))
            } else { None }
        })
    ).unwrap();

    // ---- Simplified path as a red polyline
    use plotters::style::ShapeStyle;
    chart.draw_series(LineSeries::new(
        simplified.iter().cloned(),
        ShapeStyle::from(&RED).stroke_width(1),
    )).unwrap();

    // (optional) also mark the simplified vertices
    chart.draw_series(
        simplified.iter().filter_map(|&(x, y)| {
            if x_range.contains(&x) && y_range.contains(&y) {
                Some(Circle::new((x, y), 2, RED.filled()))
            } else { None }
        })
    ).unwrap();

    root.present().unwrap();
    Ok(())
}



fn main() -> PolarsResult<()> {
    // Adjust the path to your file
    let df = LazyFrame::scan_parquet("lysaker.parquet", ScanArgsParquet::default())?
        .filter(
            col("gnss_position_longitude_deg").is_not_null()
            .and(col("gnss_position_latitude_deg").is_not_null())
        )
        .collect()?;

    let epsilon = 0.00005; 
    draw(&df, "gps_rdp.svg", epsilon)
}
