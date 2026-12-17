fn main() {
   // println!("{}", plus_one(10));
   // println!("{}", five());
   //  println!("{}", no_return_type());
    // println!("The sum is: {}", sum(10, 20));


    // ownership
    let s1 = String::from("hello");

    let len = calculate_length(s1);

    println!("The length of is {}.", len);

    println!("{}", s1);
}


fn calculate_length(s: String) -> usize {
    let length = s.len(); // len() returns the length of a String

    length
}


// fn sum(op_one: i32, op_two: i32) -> i32 {
  //  op_one + op_two
// }


// error: no return type
// fn no_return_type() {
   // 5
//}


// corrected version
// fn five() -> i32 {
   // 5
// }


// fn plus_one(op: i32) -> i32 {
  //  op + 1
// }


// turning an expression into a statement
// fn plus_one(op: i32) -> i32 {
   // op + 1; // the semi-colon converts the expression into a statement so the function will not
            // compile successfully.
// }


// using the return keyword
// fn plus_one(op: i32) -> i32 {
  //  return op + 1
// }
