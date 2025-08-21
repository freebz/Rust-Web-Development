// 코드 2-10 참조 전달하기

fn main() {
    let mut address = String::from("Street 1");

    add_postal_code(&mut address);
    
    println!("{}", address);
}

fn add_postal_code(address: &mut String) {
    address.push_str(", 1234 Kingston");
}