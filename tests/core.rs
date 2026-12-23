use ambient::*;
#[test]
fn isolated_dots_and_diff() {
    let mut c = Canvas::new(40, 15, [0, 0x040404, 0x333333, 0x555555, 0xffffff]);
    let mut d = Diff::default();
    c.dot(39.5, 29.5, 0xabcdef);
    c.dot(39., 28., 0xabcdef);
    c.dot(40., 30., 0);
    assert_eq!(c.cells[599].ch, '⢁');
    let first = d.encode(&c);
    assert!(first.contains("\x1b[38;2;171;205;239m⢁"));
    assert_eq!(d.encode(&c), "");
    c.block(1, 1, 0x121314, 0xa0b0c0);
    assert!(
        d.encode(&c)
            .contains("\x1b[2;2H\x1b[48;2;18;19;20m\x1b[38;2;160;176;192m▄")
    );
    assert_eq!(d.changed, 1);
    c.reset();
    d.encode(&c);
    assert_eq!(d.changed, 2);
}
#[test]
fn contours() {
    let mut cuts = Vec::new();
    marching_squares(&[2., -1., -1., 2.], 2, 0., |a, b, c, d| {
        cuts.push((a, b, c, d))
    });
    assert_eq!(cuts.len(), 2);
    assert_eq!(cuts[0].1, 0.);
    assert_eq!(cuts[0].2, 1.);
}
#[test]
fn simplex_continuity() {
    for k in 0..1000 {
        let t = k as f32 * 0.012;
        assert!((noise3(t, -0.17, 1.1) - noise3(t + 0.0001, -0.17, 1.1)).abs() < 0.01);
        assert!((noise2(t, 0.77) - noise2(t + 0.0001, 0.77)).abs() < 0.01)
    }
}
