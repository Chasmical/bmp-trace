# bmp-trace

A Rust port of [Potrace](https://potrace.sourceforge.net/index.html).
Currently actively worked on - see the [To-do list](#to-do-list).

## Installation

### As a dependency crate

```sh
$ cargo add bmp-trace
```

Work-In-Progress: standalone CLI tool
<!-- ### As a standalone CLI tool

```sh
$ cargo install bmp-trace -F cli
``` -->



## Implementation differences

- The tracing algorithm is similarly separated into stages, but intermediate values are dropped when
  they're no longer needed. For example, as soon as `po` is calculated, `lon` is dropped since it
  won't be used anywhere else, and when the `curve` is built, `sums` and `po` are dropped.
  This helps decrease the total memory usage a little bit.
- Decreased reference indirection in function parameters. Potrace functions accept a `privpath_t*`,
  but usually only use a very small subset of its fields. I changed the parameters to reflect what
  the functions actually use.
- Some parts of the program were also optimized slightly: decreased the overall amount of float->int
  and int->float conversions, and made some values unsigned (like `pt` - point coordinates).
- Also, it should be noted that Rust's array access (unlike C's) is bounds-checked by default,
  so there's definitely a little bit more bloat than in the original. I might optimize some places
  later so that they don't require bounds-checks at runtime though.

## To-do list

- [x] Implement reading BMP/PBM bitmap files.
- [x] Implement the decomposition of the bitmap into paths.
- [x] Implement the tracing of the paths into a vector format.
- [x] Implement writing the vector data to a SVG document.
- [ ] Adapt `bitmap_io.c` (BMP/PBM bitmap reading) to Rust properly. Current implementation is
  just a basic "translation", rather than an adaptation, so it's not as efficient as it can be.
- [ ] Implement output to DXF.
- [ ] Implement output to EPS.
- [ ] Implement output to GeoJSON.
- [ ] Implement output to PDF.
- [ ] Implement output to PGM.
- [ ] Implement output to XFIG.



## License

Licensed under [GNU GPLv2](./LICENSE), same as Potrace.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the GNU GPLv2 license, shall be
licensed as above, without any additional terms or conditions.
