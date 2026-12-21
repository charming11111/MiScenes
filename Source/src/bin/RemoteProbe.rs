#[allow(dead_code)]
#[path = "../quarbor.rs"]
mod quarbor;
fn main() -> std::io::Result<()> {
    let mut f = quarbor::connect(std::path::Path::new("便携版/直连版/remote.json"))?;
    println!("connected");
    loop {
        let b = quarbor::report(&mut f)?;
        println!("{:02X?}", b);
    }
}
