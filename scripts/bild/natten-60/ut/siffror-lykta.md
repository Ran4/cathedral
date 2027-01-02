# Vad lyktan och kartan kostar, klockan tio på kvällen

6 körningar, 404 fönster, 0 strukna för att andra tog två kärnor eller mer.

`utan-skuggor` är samma bygge med `CATHEDRAL_LANTERN_SHADOWS=0`. Gränsen för nya saker är 0,2 ms, men lyktan får kosta mer när den är tänd: det säger Rasmus.


## lyktan tänd, mot inget i handen

| Kamera | Utan, ms | Med, ms | Skillnad | ± | Varven | | Grafikkortet |
|---|---:|---:|---:|---:|---|---|---:|
| lykta-wickmarket | 8.21 | 8.66 | +0.53 | 0.05 | +0.39 +0.53 +0.57 |  | +0.36 |
| lykta-granden | 6.77 | 7.31 | +0.57 | 0.10 | +0.35 +0.57 +0.70 |  | +0.35 |
| lykta-butiken | 7.16 | 7.79 | +0.54 | 0.06 | +0.73 +0.54 +0.54 |  | +0.37 |
| lykta-oxen | 7.01 | 7.65 | +0.53 | 0.07 | +0.66 +0.53 +0.42 |  | +0.22 |
| lykta-bradet | 6.84 | 7.48 | +0.64 | 0.02 | +0.64 +0.69 +0.63 |  | +0.26 |
| lykta-kammaren | 7.82 | 8.44 | +0.63 | 0.06 | +0.65 +0.47 +0.63 |  | +0.38 |

Median av alla platser: +0.56 ms. Som mest: +0.64 ms.

## varav dess skuggor

| Kamera | Utan, ms | Med, ms | Skillnad | ± | Varven | | Grafikkortet |
|---|---:|---:|---:|---:|---|---|---:|
| lykta-wickmarket | 7.77 | 8.66 | +0.87 | 0.07 | +0.87 +0.83 +1.04 |  | +0.46 |
| lykta-granden | 6.10 | 7.31 | +1.21 | 0.10 | +1.03 +1.21 +1.37 |  | +0.46 |
| lykta-butiken | 6.82 | 7.79 | +0.92 | 0.02 | +0.92 +0.92 +0.98 |  | +0.44 |
| lykta-oxen | 6.37 | 7.65 | +1.16 | 0.14 | +0.95 +1.42 +1.16 |  | +0.32 |
| lykta-bradet | 6.45 | 7.48 | +1.02 | 0.04 | +1.01 +1.13 +1.02 |  | +0.41 |
| lykta-kammaren | 7.44 | 8.44 | +0.99 | 0.02 | +0.99 +1.05 +0.98 |  | +0.40 |

Median av alla platser: +1.00 ms. Som mest: +1.21 ms.

## kartan uppe, mot inget i handen

| Kamera | Utan, ms | Med, ms | Skillnad | ± | Varven | | Grafikkortet |
|---|---:|---:|---:|---:|---|---|---:|
| lykta-wickmarket | 8.21 | 8.18 | +0.04 | 0.03 | +0.04 +0.05 -0.05 |  | +0.02 |
| lykta-granden | 6.77 | 6.89 | +0.09 | 0.03 | +0.09 +0.02 +0.12 |  | -0.01 |
| lykta-butiken | 7.16 | 7.46 | +0.20 | 0.07 | +0.40 +0.19 +0.20 |  | +0.35 |
| lykta-oxen | 7.01 | 7.18 | -0.07 | 0.13 | +0.26 -0.07 -0.16 |  | +0.28 |
| lykta-bradet | 6.84 | 6.78 | -0.06 | 0.05 | +0.04 -0.13 -0.06 |  | -0.08 |
| lykta-kammaren | 7.82 | 8.08 | +0.17 | 0.05 | +0.30 +0.17 +0.12 |  | +0.25 |

Median av alla platser: +0.06 ms. Som mest: +0.20 ms.
