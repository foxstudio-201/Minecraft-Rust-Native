use crate::assets::Image;
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Edge {
    pub dir: u8,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}
#[derive(Clone, Debug)]
pub struct Quad {
    pub side: u8,
    pub v: [[f32; 5]; 4],
}
pub fn edges(img: &Image) -> Vec<Edge> {
    let (w, h) = (img.width, img.height);
    let opaque = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && img.rgba[(y as usize * w + x as usize) * 4 + 3] != 0
    };
    let mut out = Vec::new();
    for (dir, (dx, dy)) in [(0, (0, -1)), (1, (0, 1)), (2, (-1, 0)), (3, (1, 0))] {
        let horizontal = dy != 0;
        for p in 0..if horizontal { h } else { w } {
            let mut start = None;
            for t in 0..=if horizontal { w } else { h } {
                let (x, y) = if horizontal { (t, p) } else { (p, t) };
                let on =
                    opaque(x as isize, y as isize) && !opaque(x as isize + dx, y as isize + dy);
                if on && start.is_none() {
                    start = Some(t);
                }
                if !on {
                    if let Some(s) = start.take() {
                        let (x0, y0, x1, y1) = if horizontal {
                            (s, p, t - 1, p)
                        } else {
                            (p, s, p, t - 1)
                        };
                        out.push(Edge {
                            dir,
                            x0,
                            y0,
                            x1,
                            y1,
                        });
                    }
                }
            }
        }
    }
    out
}
pub fn quads(img: &Image, edges: &[Edge]) -> Vec<Quad> {
    let (w, h) = (img.width as f32, img.height as f32);
    let (z0, z1) = (7.5f32 / 16., 8.5f32 / 16.);
    let (fz0, fz1) = (7.51f32 / 16., 8.49f32 / 16.);
    let mut out = vec![
        Quad {
            side: 4,
            v: [
                [0., 1., fz1, 0., 0.],
                [0., 0., fz1, 0., 1.],
                [1., 0., fz1, 1., 1.],
                [1., 1., fz1, 1., 0.],
            ],
        },
        Quad {
            side: 5,
            v: [
                [1., 1., fz0, 1., 0.],
                [1., 0., fz0, 1., 1.],
                [0., 0., fz0, 0., 1.],
                [0., 1., fz0, 0., 0.],
            ],
        },
    ];
    for e in edges {
        let (x0, y0, x1, y1) = (e.x0 as f32, e.y0 as f32, e.x1 as f32, e.y1 as f32);
        let (ua, ub) = ((x0 + 0.01) / w, (x1 + 1. - 0.01) / w);
        let (va, vb) = ((y0 + 0.01) / h, (y1 + 1. - 0.01) / h);
        let (a, b) = (x0 / w, (x1 + 1.) / w);
        let (t, bt) = (1. - y0 / h, 1. - (y1 + 1.) / h);
        let quad = match e.dir {
            0 => Quad {
                side: 0,
                v: [
                    [a, t, z0, ua, va],
                    [a, t, z1, ua, vb],
                    [b, t, z1, ub, vb],
                    [b, t, z0, ub, va],
                ],
            },
            1 => Quad {
                side: 1,
                v: [
                    [a, bt, z1, ua, va],
                    [a, bt, z0, ua, vb],
                    [b, bt, z0, ub, vb],
                    [b, bt, z1, ub, va],
                ],
            },
            2 => Quad {
                side: 2,
                v: [
                    [a, t, z0, ub, va],
                    [a, bt, z0, ub, vb],
                    [a, bt, z1, ua, vb],
                    [a, t, z1, ua, va],
                ],
            },
            _ => Quad {
                side: 3,
                v: [
                    [b, t, z1, ub, va],
                    [b, bt, z1, ub, vb],
                    [b, bt, z0, ua, vb],
                    [b, t, z0, ua, va],
                ],
            },
        };
        out.push(quad);
    }
    out
}
