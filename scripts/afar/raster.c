// Draws triangles as a graphics card does, on the processor: a picture with its depth, or the depth alone
// as the sun sees it. gcc -O3 -march=native -fopenmp -shared -fPIC -o raster.so raster.c -lm
#include <math.h>
#include <stdlib.h>
#include <string.h>

#define BAND 64

typedef struct { float p[3][4]; int tri; } Cut;

static float side(const float *a, const float *b, float x, float y) {
    return (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]);
}

// Corners in clip space (x, y, z, w), four numbers each, and three of them for each triangle. `seen` gets the number
// of the triangle in front at each point, or -1, `near` one over how far it is away, and `where` the weights of two of
// its corners there. Both sides of a triangle are drawn where `both` says so.
void draw(const float *corners, const int *faces, long count, const unsigned char *both, int wide, int high,
          float *near, int *seen, float *where) {
    for (long k = 0; k < (long)wide * high; k++) { near[k] = 0; seen[k] = -1; }
    int bands = (high + BAND - 1) / BAND;
    // The triangles on the screen, cut at the eye.
    Cut *cuts = malloc(sizeof(Cut) * 2 * count);
    long n = 0;
    for (long i = 0; i < count; i++) {
        float in[3][4], out[4][4];
        int m = 0;
        for (int a = 0; a < 3; a++) memcpy(in[a], corners + 4 * (long)faces[3 * i + a], 16);
        if ((in[0][0] > in[0][3] && in[1][0] > in[1][3] && in[2][0] > in[2][3]) ||
            (in[0][0] < -in[0][3] && in[1][0] < -in[1][3] && in[2][0] < -in[2][3]) ||
            (in[0][1] > in[0][3] && in[1][1] > in[1][3] && in[2][1] > in[2][3]) ||
            (in[0][1] < -in[0][3] && in[1][1] < -in[1][3] && in[2][1] < -in[2][3])) continue;
        for (int a = 0; a < 3; a++) {
            const float *A = in[a], *B = in[(a + 1) % 3];
            float da = A[3] - 0.05f, db = B[3] - 0.05f;
            if (da >= 0) memcpy(out[m++], A, 16);
            if ((da >= 0) != (db >= 0)) {
                float s = da / (da - db);
                for (int c = 0; c < 4; c++) out[m][c] = A[c] + s * (B[c] - A[c]);
                m++;
            }
        }
        for (int q = 1; q + 1 < m; q++) {
            Cut *cut = &cuts[n];
            const float *P[3] = {out[0], out[q], out[q + 1]};
            for (int a = 0; a < 3; a++) {
                float w = 1 / P[a][3];
                cut->p[a][0] = (P[a][0] * w * 0.5f + 0.5f) * wide;
                cut->p[a][1] = (0.5f - P[a][1] * w * 0.5f) * high;
                cut->p[a][2] = w;
            }
            float area = side(cut->p[0], cut->p[1], cut->p[2][0], cut->p[2][1]);
            if (area == 0 || (area > 0 && !both[i])) continue;
            cut->tri = i;
            n++;
        }
    }
#pragma omp parallel for schedule(dynamic)
    for (int band = 0; band < bands; band++) {
        int from = band * BAND, to = from + BAND < high ? from + BAND : high;
        for (long i = 0; i < n; i++) {
            const float *A = cuts[i].p[0], *B = cuts[i].p[1], *C = cuts[i].p[2];
            float low = fminf(A[1], fminf(B[1], C[1])), top = fmaxf(A[1], fmaxf(B[1], C[1]));
            if (top < from || low > to) continue;
            float area = side(A, B, C[0], C[1]);
            int x0 = fmaxf(0, floorf(fminf(A[0], fminf(B[0], C[0])))), x1 = fminf(wide - 1, ceilf(fmaxf(A[0], fmaxf(B[0], C[0]))));
            int y0 = fmaxf(from, floorf(low)), y1 = fminf(to - 1, ceilf(top));
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++) {
                    float X = x + 0.5f, Y = y + 0.5f;
                    float a = side(B, C, X, Y) / area, b = side(C, A, X, Y) / area, c = 1 - a - b;
                    if (a < 0 || b < 0 || c < 0) continue;
                    float d = a * A[2] + b * B[2] + c * C[2];
                    long k = (long)y * wide + x;
                    if (d > near[k]) {
                        near[k] = d;
                        seen[k] = cuts[i].tri;
                        where[2 * k] = a;
                        where[2 * k + 1] = b;
                    }
                }
        }
    }
    free(cuts);
}

// The depth alone, straight on: corners in points of the picture, and how far they are towards the light.
void depth(const float *corners, const int *faces, long count, int wide, int high, float *near) {
    for (long k = 0; k < (long)wide * high; k++) near[k] = -1e30f;
    int bands = (high + BAND - 1) / BAND;
#pragma omp parallel for schedule(dynamic)
    for (int band = 0; band < bands; band++) {
        int from = band * BAND, to = from + BAND < high ? from + BAND : high;
        for (long i = 0; i < count; i++) {
            const float *A = corners + 3 * (long)faces[3 * i], *B = corners + 3 * (long)faces[3 * i + 1],
                        *C = corners + 3 * (long)faces[3 * i + 2];
            float low = fminf(A[1], fminf(B[1], C[1])), top = fmaxf(A[1], fmaxf(B[1], C[1]));
            if (top < from || low > to) continue;
            float area = side(A, B, C[0], C[1]);
            if (area == 0) continue;
            int x0 = fmaxf(0, floorf(fminf(A[0], fminf(B[0], C[0])))), x1 = fminf(wide - 1, ceilf(fmaxf(A[0], fmaxf(B[0], C[0]))));
            int y0 = fmaxf(from, floorf(low)), y1 = fminf(to - 1, ceilf(top));
            for (int y = y0; y <= y1; y++)
                for (int x = x0; x <= x1; x++) {
                    float X = x + 0.5f, Y = y + 0.5f;
                    float a = side(B, C, X, Y) / area, b = side(C, A, X, Y) / area, c = 1 - a - b;
                    if (a < 0 || b < 0 || c < 0) continue;
                    float d = a * A[2] + b * B[2] + c * C[2];
                    long k = (long)y * wide + x;
                    if (d > near[k]) near[k] = d;
                }
        }
    }
}
