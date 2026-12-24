//! Cross-check fast_qr output against an independent decoder (rqrr).

use fast_qr::{Mask, Mode, QRBuilder, ECL};

fn mask_from(n: usize) -> Mask {
    match n {
        0 => Mask::Checkerboard,
        1 => Mask::HorizontalLines,
        2 => Mask::VerticalLines,
        3 => Mask::DiagonalLines,
        4 => Mask::LargeCheckerboard,
        5 => Mask::Fields,
        6 => Mask::Diamonds,
        7 => Mask::Meadow,
        _ => unreachable!(),
    }
}

fn payload(i: usize) -> (Vec<u8>, Mode) {
    let alphabet = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
    match i % 3 {
        0 => {
            let len = 1 + (i * 7) % 60;
            (
                (0..len).map(|j| b'0' + ((j + i) % 10) as u8).collect(),
                Mode::Numeric,
            )
        }
        1 => {
            let len = 1 + (i * 5) % 50;
            (
                (0..len)
                    .map(|j| alphabet[(j * 3 + i) % alphabet.len()])
                    .collect(),
                Mode::Alphanumeric,
            )
        }
        _ => {
            let len = 1 + (i * 11) % 80;
            (
                (0..len)
                    .map(|j| b'a' + ((j * 7 + i * 13) % 26) as u8)
                    .collect(),
                Mode::Byte,
            )
        }
    }
}

fn decode(qr: &fast_qr::QRCode, input: &[u8]) {
    let scale = 4usize;
    let quiet = 4usize;
    let side = qr.size + quiet * 2;
    let pixels = side * scale;
    let mut img = rqrr::PreparedImage::prepare_from_bitmap(pixels, pixels, |x, y| {
        let mx = x / scale;
        let my = y / scale;
        if mx < quiet || my < quiet || mx >= quiet + qr.size || my >= quiet + qr.size {
            return false;
        }
        qr[y / scale - quiet][x / scale - quiet].value()
    });
    let grids = img.detect_grids();
    assert_eq!(grids.len(), 1, "expected one grid for input {input:?}");
    let (meta, text) = grids[0].decode().expect("independent decode");
    assert_eq!(meta.version.0, qr.version.unwrap() as usize + 1);
    assert_eq!(meta.mask as usize, qr.mask.unwrap() as usize);
    assert_eq!(text.as_bytes(), input);
}

#[test]
fn decode_200_codes_with_rqrr() {
    let ecls = [ECL::L, ECL::M, ECL::Q, ECL::H];
    for i in 0..200usize {
        let (input, mode) = payload(i);
        let ecl = ecls[i % 4];
        let mask = if i % 2 == 0 {
            Some(mask_from(i % 8))
        } else {
            None
        };
        let mut builder = QRBuilder::new(input.clone());
        builder.mode(mode).ecl(ecl);
        if let Some(mask) = mask {
            builder.mask(mask);
        }
        let auto = builder.build().expect("auto build");
        // Every fourth code also forces the minimum version or a larger one.
        let qr = if i % 4 == 0 {
            let needed = auto.version.unwrap() as usize + 1;
            let forced = (needed + (i % 3)).min(40) as u8;
            let mut forced_builder = QRBuilder::new(input.clone());
            forced_builder.mode(mode).ecl(ecl);
            if let Some(mask) = mask {
                forced_builder.mask(mask);
            }
            let version = match forced {
                1 => fast_qr::Version::V01,
                2 => fast_qr::Version::V02,
                3 => fast_qr::Version::V03,
                4 => fast_qr::Version::V04,
                5 => fast_qr::Version::V05,
                6 => fast_qr::Version::V06,
                7 => fast_qr::Version::V07,
                8 => fast_qr::Version::V08,
                9 => fast_qr::Version::V09,
                10 => fast_qr::Version::V10,
                11 => fast_qr::Version::V11,
                12 => fast_qr::Version::V12,
                13 => fast_qr::Version::V13,
                _ => unreachable!(),
            };
            forced_builder.version(version);
            forced_builder.build().expect("forced build")
        } else {
            auto
        };
        decode(&qr, &input);
    }
}
