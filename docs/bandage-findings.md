# Bandage findings and baseline

Run from the repository root:

```sh
bandage --baseline bandage-baseline.json --fail-on error
```

`bandage.toml` lists `bqr`, `bqr.image` and `bqr.io` in `public_packages`: their public API is used outside this workspace, so unused-export warnings are false findings for a published library.

All dead code, duplicate blocks and test-only definitions found by bandage were fixed. The baseline contains only high-complexity warnings, each kept because the branch layout mirrors the upstream algorithm being matched (often byte-exact or pixel-exact).

| Finding | Reason |
|---|---|
| `high-complexity:image/clip.blood:bqr.image.binary_search_intersect` | tiny-skia cubic clipping binary search; branch order mirrors the upstream solver. |
| `high-complexity:image/clip.blood:bqr.image.chop_quad_in_y` | tiny-skia quadratic clipping loop; kept as one pass over fixed-point edges. |
| `high-complexity:image/clip.blood:bqr.image.cubic_roots_real` | tiny-skia cubic root solver; branch structure is the numerical algorithm. |
| `high-complexity:image/clip.blood:bqr.image.cubic_roots_valid_t` | tiny-skia cubic root validity filter; one ordered range check. |
| `high-complexity:image/color.blood:bqr.image.parse_number` | svgtypes number scanner; state machine kept close to upstream error order. |
| `high-complexity:image/embed_data.blood:bqr.image.emb_data_process` | data-url header/body scanner; single pass over the header rules. |
| `high-complexity:image/embed_data.blood:bqr.image.emb_decode_data_body` | data-url body decoder; one pass with the upstream size and alphabet gates. |
| `high-complexity:image/embed_data.blood:bqr.image.emb_imagesize` | imagesize format sniffers; flat format chain matches the crate. |
| `high-complexity:image/embed_data.blood:bqr.image.emb_parse_mime_header` | data-url MIME header parser; one pass over token classes. |
| `high-complexity:image/embed_num.blood:bqr.image.emb_parse_number` | svgtypes length number scanner; state machine kept close to upstream. |
| `high-complexity:image/embed_paint.blood:bqr.image.emb_paint_raster` | raster placement, sampling and compositing; flat dispatch mirrors resvg. |
| `high-complexity:image/embed_paint.blood:bqr.image.emb_resolve` | embedded href resolution priority; one ordered list of sources. |
| `high-complexity:image/embed_paint.blood:bqr.image.emb_place` | usvg image placement and overflow gates; one ordered geometry pass. |
| `high-complexity:image/embed_raster.blood:bqr.image.emb_decode_raster` | raster format decode and premultiply; branch layout follows resvg/image. |
| `high-complexity:image/embed_raster.blood:bqr.image.emb_jpeg_is_cmyk` | JPEG marker scan for CMYk layout; one pass over marker segments. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_check_attr` | SVG attribute feature check; table-like branch list is easier to audit as one unit. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_check_style_value` | SVG style feature check; branch list mirrors usvg support. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_entity_ok` | XML entity validator; one pass over legal entity forms. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_parse_aspect_ratio` | SVG preserveAspectRatio parser; ordered token branches mirror usvg. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_svg_check` | XML/SVG feature scanner; explicit branches match the usvg feature list. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_svg_meta` | SVG root metadata extraction; one ordered viewBox/transform pass. |
| `high-complexity:image/embed_svg.blood:bqr.image.emb_svg_restore_size` | SVG root size restoration; single pass over the six length fields. |
| `high-complexity:image/embed_use.blood:bqr.image.emb_svg_prepare` | symbol/use rewrite pass; ordered scanner mirrors usvg expansion. |
| `high-complexity:image/embed_use.blood:bqr.image.eu_collect_symbols` | symbol collector; one scanner over tags and attributes. |
| `high-complexity:image/embed_use.blood:bqr.image.eu_parse_attrs` | use/symbol attribute parser; flat token branches. |
| `high-complexity:image/geom.blood:bqr.image.scan_edges` | tiny-skia supersampled edge walk; one pass with linked edge state. |
| `high-complexity:image/image.blood:bqr.image.build_layers` | layer builder; flat list of shape/color options. |
| `high-complexity:image/image.blood:bqr.image.render_premult` | compositing dispatcher; flat shape branches keep paint order explicit. |
| `high-complexity:image/image_bg.blood:bqr.image.paint_image_background` | rect transform and tiny-skia bounds gates; one ordered pass. |
| `high-complexity:image/shapes.blood:bqr.image.circle_edges_append` | circle edge generation; bbox and edge loops mirror tiny-skia. |
| `high-complexity:image/shapes.blood:bqr.image.hairline_edge` | tiny-skia hairline edge builder; arithmetic order is load-bearing. |
| `high-complexity:image/shapes.blood:bqr.image.poly_edges_append` | polygon edge generation; bbox and edge loops mirror tiny-skia. |
| `high-complexity:image/shapes.blood:bqr.image.round_fill_edges_append` | rounded-square fill edges; bbox and edge loops mirror tiny-skia. |
| `high-complexity:image/shapes.blood:bqr.image.round_hairline_stroke` | tiny-skia hairline stroke; flat fixed-point branches. |
| `high-complexity:image/shapes.blood:bqr.image.round_stroke_edges_append` | rounded-square stroke edges; bbox and edge loops mirror tiny-skia. |
| `high-complexity:bqr/matrix.blood:bqr.types_span` | module type span; flat per-column switch matches ModuleType order. |
| `high-complexity:oracle/main.blood:conform.bench` | split would obscure a fidelity-critical pass; see the function comments. |
| `high-complexity:oracle/main.blood:conform.render_options` | split would obscure a fidelity-critical pass; see the function comments. |
| `high-complexity:bqr/svg.blood:bqr.write_builtin_path_data` | SVG shape path writer; one switch over built-in shape templates. |
