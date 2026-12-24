# bqr benchmark (against fast_qr 0.15.0)

rounds=15, target=20 ms per sample; medians of per-iteration ns; Intel i5-10500T, Linux

## Speed

| case | bqr ns/op | fast_qr ns/op | ratio |
|---|---:|---:|---:|
| v1 | 1580.2 | 37967.7 | 0.042 |
| v3 | 2009.1 | 68291.9 | 0.029 |
| v10 | 6279.5 | 236458.3 | 0.027 |
| v25 | 20775.7 | 918513.5 | 0.023 |
| v40 | 43285.8 | 2149254.9 | 0.020 |
| full-v40 | 42283.8 | 1924559.9 | 0.022 |
| payload | 1949.0 | 55547.8 | 0.035 |
| numeric | 12233.4 | 413649.0 | 0.030 |
| alphanumeric | 17551.9 | 640669.6 | 0.027 |
| render-svg-square-v3 | 6180.1 | 36840.0 | 0.168 |
| render-png-v3 | 9433.9 | 262075.5 | 0.036 |
| render-pixmap-v3 | 6277.4 | 275996.5 | 0.023 |

## Peak memory

| case | bqr MiB | fast_qr MiB |
|---|---:|---:|
| full-v40 | 3.3 | 4.7 |
| render-png-v40 | 4.2 | 10.9 |

## Binary size (stripped minimal encode program)

| program | bytes |
|---|---:|
| bqr | 159544 |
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
