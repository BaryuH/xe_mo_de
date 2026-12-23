use ambient::*;
#[test]
fn plugins_across_panes() {
    for s in THEMES {
        let mut scene = (s.init)(40, 15);
        let mut d = Diff::default();
        for (w, h) in [(40, 15), (180, 50), (80, 24), (41, 16)] {
            scene.resize(w, h);
            let mut c = Canvas::new(w, h, s.palette);
            let mut changing = 0;
            for f in 0..22 {
                scene.update(if f % 2 == 0 { 1. / 60. } else { 1. / 15. });
                c.reset();
                scene.render(&mut c);
                let bytes = d.encode(&c);
                assert!(!bytes.contains("\x1b[2J"));
                if f > 0 && d.changed > 0 {
                    changing += 1
                }
                assert!(
                    c.cells
                        .iter()
                        .all(|p| !p.ch.is_control() && p.bg <= 0xffffff && p.fg <= 0xffffff)
                );
            }
            assert!(changing >= 3, "{} {w}x{h} static", s.id);
        }
        println!("{}: resize + dt + diff passed", s.id);
    }
}
