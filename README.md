<p align="center"><img src="docs/social.png" alt="bqr: QR code generator for the Blood language. SVG, PNG, terminal." width="600"></p>

# bqr

[![BloodPkg](https://bloodpkg.org/badge/b-kingston/bqr.svg)](https://bloodpkg.org/pkg/b-kingston/bqr/)

bqr is a QR code encoder and terminal, SVG and PNG renderer for the Blood programming language, matching fast_qr 0.15.0.

Documentation: [blood-qr.org](https://blood-qr.org/). For coding agents: [llms.txt](https://blood-qr.org/llms.txt).

Requires Blood 0.0.23.

MIT; ported code is credited in [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).

## Install
From an empty directory:

```sh
blood new app
cd app
blood pkg add github:B-Kingston/bqr@v0.2.1 --path bqr
blood pkg add github:B-Kingston/bqr@v0.2.1 --path image --name bqr.image
blood pkg add github:B-Kingston/bqr@v0.2.1 --path io --name bqr.io --caps Env,Fs,Stdio
```

Each companion package fetches `bqr` from the same tag, so any one can be added alone. Save an example below as `main.blood` and run its command.

## Examples
Terminal (`examples/terminal.blood`, save as `main.blood`; run `blood run app.terminal`):

```blood
namespace app.terminal

pub fn main() -> u8 needs { std.sys.Env, std.sys.Stdio } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default()) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    bqr.io.print(code) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

SVG (`examples/svg.blood`, save as `main.blood`; run `blood run app.svg`):

```blood
namespace app.svg

pub fn main() -> u8 needs { std.sys.Fs } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default()) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    let svg = bqr.to_svg(code, bqr.SvgOptions.default().with_margin(2u64))
    bqr.io.write_text_file("qr.svg", svg) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

PNG with a logo (`examples/png_logo.blood`, save as `main.blood`; run `blood run app.png_logo`):

```blood
namespace app.png_logo

pub fn main() -> u8 needs { std.sys.Fs } {
    let code = bqr.encode(b"https://example.com/", bqr.Options.default().with_ecl(.H)) catch { bqr.Error.EncodedData | bqr.Error.SpecifiedVersion | bqr.Error.SpecifiedMode | bqr.Error.InvalidSize => return 1u8 }
    let logo = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 8 8'%3E%3Ccircle cx='4' cy='4' r='4' fill='%23e63946'/%3E%3C/svg%3E"
    let svg = bqr.SvgOptions.default()
        .with_image(logo)
        .with_image_background_color(bqr.Color.from_text("#ffffff"))
    let options = bqr.image.Options.default().with_svg(svg).with_fit_width(370u64)
    let png = bqr.image.to_png(code, options) catch { bqr.image.Error.ZeroSize { .. } | bqr.image.Error.TooLarge { .. } | bqr.image.Error.UnsupportedShape | bqr.image.Error.UnsupportedSvgFeature { .. } | bqr.image.Error.NoPainter => return 1u8 }
    std.sys.Fs.write("qr.png", png.into_vec()) catch { std.sys.IoError { .. } => return 1u8 }
    0u8
}
```

## Compared with fast_qr 0.15.0

| | bqr |
|---|---|
| Encoding | 21 to 46 times faster |
| Drawing SVG / PNG | 5 / 37 times faster |
| Peak memory, large PNG | 2.4 MiB, fast_qr 9.9 MiB |
| Smallest program | 138 kB, fast_qr 361 kB |
| PNG files | 2.8 to 43 times smaller, same pixels |
| SVG files | identical |

Measured with 0.2.1 on an Intel i5-10500T running Linux; the encoding range also covers an Apple M4 Pro.

## Options
| Where | Option | Default | Meaning |
|---|---|---|---|
| `bqr.Options` | `ecl` | `Q` | Error correction level |
| `bqr.Options` | `mode`, `version`, `mask` | automatic | Force one choice |
| `bqr.SvgOptions` | `margin` | 4 modules | Quiet zone |
| `bqr.SvgOptions` | `shapes`, `module_color`, `background_color` | square, black on white | Module drawing |
| `bqr.SvgOptions` | `image` and its background options | none | Logo href and placement |
| `bqr.image.Options` | `fit_width`, `fit_height` | unscaled | Output pixel bounds |

## Differences from fast_qr
`AGENTS.md` lists every difference. In summary:

- JPEG and SVG logos are rendered in Blood and are not pixel-equal to fast_qr's resvg output.
- Local image hrefs are never opened; pass bytes with `Options.with_image_bytes` or `with_image_file`.
- Unsupported nested SVG features fail with `Error.UnsupportedSvgFeature`, and custom `Shape.Command` layers fail in the rasterizer.
- Invalid color byte lengths produce white; image sizes are checked before allocation.
- `QrCode.default` sets concrete metadata and adds `Error.InvalidSize`.

## Development

Layout, full API signatures, limits, errors and change rules are in [AGENTS.md](AGENTS.md).
