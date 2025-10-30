fn main() {
    let s1 = String::from("Test");
    let s2 = s1.clone();

    takes_ownership(s1);

    let x: u32 = 32;

    makes_copy(x);

    println!("X is still here somewhere! {x}");
    println!("s1 isn't though... But s2 is here! {s2}");
    
    


}

fn takes_ownership(some_string: String) {
    println!("Hellow there, {some_string}!");

}

fn makes_copy(some_number: u32) {
    println!("Hello there, {some_number}!");
    
}
