fn main() {
  let num = 5;

  let result = if num == 5 { num } else { 0 };

  println!("{}", result);


  // loops
  let mut counter = 0;
  let result = loop {
    counter += 1;

    if counter == 10 {
        break counter * 2;
    }
  }; 

  println!("The resutlt is: {}", result);
}
