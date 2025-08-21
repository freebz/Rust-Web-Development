// 코드 2-9 함수에서 소유권을 다루기

fn main() {
    let address = String::from("Street 1");

    let a = add_postal_code(address);
    println!("{}", a);
}

fn add_postal_code(mut address: String) -> String {
    address.push_str(", 1234 Kingston");
    address
}