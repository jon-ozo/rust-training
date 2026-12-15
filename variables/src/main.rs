fn main() {
    // let var = 5;
    // println!("{var}");

    // this will throw an error cos variables are immutable by default.
    // var = 4;
    // println!("{var}");
   
    // can not be mutable so this will throw an error. Also, const variables are recommended to be in capital letters so rust will throw a warning to that effect.
    // const mut TEST: u32 = 30;
    // println!("{TEST}")
    
    // error: missing type
    // const TEST = 20;
    // println!("{TEST}");
    
    // correct use of variables
    // let var = 30;
    // let mut another_var = 20;
    // println!("{another_var}");
    // another_var = 5;
    // const TEST: i16 = 10;

    // println!("var = {var} | another_var = {another_var} | test = {TEST}");
    
    // shadowing - allows 2 variables share the same name. 
    // let var = 30;
    // let var = 20;

    // println!("{var}, {var}"); // output: 20, 20
    
    let mut test = 20;
    let test = test + test;

    println!("{}", test);
}
