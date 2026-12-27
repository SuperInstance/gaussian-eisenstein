use gaussian_eisenstein::*;
fn main() {
    for z in [
        Gaussian::new(65, 0),
        Gaussian::new(10, 10),
        Gaussian::new(3, 4),
    ] {
        println!("{z:?} norm={} factors={:?}", z.norm(), z.factorize());
    }
    for z in [Eisenstein::new(7, 0), Eisenstein::new(10, 5)] {
        println!("{z:?} norm={} factors={:?}", z.norm(), z.factorize());
    }
}
