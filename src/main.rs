 use std::io;

//test
fn main() {
    let mut m: String = String::new();
    let mut v: String = String::new();

    println! {"Podaj Masę a potem prętkość w metrach na sekundę"};
    io::stdin().read_line(&mut m).expect("Failed to read line");
    io::stdin().read_line(&mut v).expect("Failed to read line");
    let m: f64 = m.trim().replace(",",".").parse().expect("Not a number");
    let v: f64 = v.trim().replace(",",".").parse().expect("Not a number");
    let ek: f64 = m * (v*v) / 2.0;
    println! {"energia Kinetyczna = {ek}"};
}