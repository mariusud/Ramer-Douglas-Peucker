# Ramer-Douglas-Peucker

A Rust implementation of the [Ramer–Douglas–Peucker (RDP)](https://en.m.wikipedia.org/wiki/Ramer%E2%80%93Douglas%E2%80%93Peucker_algorithm) line simplification algorithm.

## Example

Run `cargo build` to test my example.

<p align="center">
  <img src="assets/gps_rdp.svg" alt="RDP simplification preview" width="560">
</p>

## References

- [geo::simplify crate](https://docs.rs/geo/latest/src/geo/algorithm/simplify.rs)
- **Douglas, D.H.**, **Peucker, T.K.**, 1973.  
  _Algorithms for the reduction of the number of points required to represent a digitized line or its caricature._  
  _Cartographica: The International Journal for Geographic Information and Geovisualization_ 10, 112–122.  
  [DOI](http://dx.doi.org/10.3138/FM57-6770-U75U-7727)
