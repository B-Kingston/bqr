# bqr benchmark (against fast_qr 0.15.0)

rounds=2, target=20 ms per sample; medians of per-iteration ns

## Speed

| case | bqr ns/op | fast_qr ns/op | ratio |
|---|---:|---:|---:|
| v1 | 2469.3 | 58378.9 | 0.042 |
| v3 | 2645.5 | 90408.5 | 0.029 |
| v10 | 10018.0 | 283487.4 | 0.035 |
| v25 | 27558.8 | 1419792.5 | 0.019 |
| v40 | 56371.8 | 3207236.9 | 0.018 |
| full-v40 | 71253.3 | 3130104.0 | 0.023 |
| payload | 3028.0 | 105347.4 | 0.029 |
| numeric | 13952.1 | 711439.7 | 0.020 |
| alphanumeric | 28853.5 | 1111993.8 | 0.026 |
| render-svg-square-v3 | 9100.5 | 53550.4 | 0.170 |
| render-png-v3 | 14314.2 | 438407.9 | 0.033 |
| render-pixmap-v3 | 7847.9 | 350554.5 | 0.022 |

## Peak memory

| case | bqr MiB | fast_qr MiB |
|---|---:|---:|
| full-v40 | 3.7 | 4.6 |
| render-png-v40 | 4.5 | 10.9 |

## Binary size (stripped minimal encode program)

| program | bytes |
|---|---:|
| bqr | 159928 |
| fast_qr | 369312 |

## PNG size

| case | bqr bytes | fast_qr bytes | ratio |
|---|---:|---:|---:|
| v1 default | 193 | 718 | 0.269 |
| v3 default | 265 | 1195 | 0.222 |
| v10 default | 647 | 3871 | 0.167 |
| v40 default | 3407 | 31982 | 0.107 |
| Q default | 227 | 950 | 0.239 |
| trans bg+mod | 241 | 2712 | 0.089 |
| circle | 436 | 2124 | 0.205 |
| diamond trans | 417 | 2403 | 0.174 |
| layered | 432 | 1733 | 0.249 |
| rounded | 993 | 2818 | 0.352 |
| fit 800x1000 | 1226 | 43744 | 0.028 |
| circle 200 | 10326 | 46590 | 0.222 |

## SVG size

| case | bqr bytes | fast_qr bytes | ratio |
|---|---:|---:|---:|
| v1 default | 2920 | 2920 | 1.000 |
| v3 default | 5676 | 5676 | 1.000 |
| v10 default | 20999 | 20999 | 1.000 |
| v40 default | 220952 | 220952 | 1.000 |
| Q default | 4171 | 4171 | 1.000 |
| trans bg+mod | 4173 | 4173 | 1.000 |
| circle | 8309 | 8309 | 1.000 |
| diamond trans | 9584 | 9584 | 1.000 |
| layered | 12367 | 12367 | 1.000 |
| rounded | 12681 | 12681 | 1.000 |
| fit 800x1000 | 5224 | 5224 | 1.000 |
| circle 200 | 10430 | 10430 | 1.000 |
