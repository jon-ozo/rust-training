use std::io;

fn main() {
    // integer and floating data types
   // let num1 = 5;
   // let num2 = 7;

   // println!("{}", num1 / num2);


   // let num1: f32 = 5.0 ;
   // let num2: f32 = 7.0;

   // println!("{}", num1 / num2);


   // let num1 = 5.0;
   // let num2 = 7.0;
   // let result: f32 = num1 / num2;

   // println!("{}", num1 / num2);
   
    // tuple data types
    let tup: (i32, bool) = (30, true);

    // println!("{tup}"); // error: doesnt implement std::fmt::Display
    
    // destructuring a tuple
    let (a, b) = tup;

    println!("{} {}", a, b); // output: 30 true

    // accessing a tuple using the . operator and the index of each element in the tuple
    let val_one = tup.0; 
    let val_two = tup.1;

    println!("{} {}", val_one, val_two); // output: 30 true
    
    // the same principles of a variable being immutable by default unless the 'mut' keyword is applied, applies to a tuple
    // tup.0 = 10;
    // tup.1 = false;

    // println!("{} {}", tup.0, tup.1); // error: cannot assign to tup as tup is not declared as
                                     // mutable

    // arrays 
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    // println!("{}", arr[3]);

    println!("Enter an array index.");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to readline.");

    let index: usize = index.trim().parse().expect("Index entered was not a number.");
    
    println!("The value of the elemenet at {index} is: {}", arr[index]);

}
