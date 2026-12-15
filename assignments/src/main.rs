// assignments

// fn fahrenheit_to_celsius(fah: f32) {
    // let c: f32 = (fah - 32.0) * 1.8;

   // println!("The celsius is: {}", c);
// }


// fn celsius_to_fahrenheit(c: f32) -> f32 {
   // (c * 1.8) + 32.0
// }


// fn fib_recursive(n: u32) -> u32 {
    // if n <= 1 {
       // n
    // } else {
     //   fib_recursive(n - 1) + fib(n - 2)
   // }
// }


// fn get_sum_recursive(n: u32) -> u32 {
    // if n == 1 {
       // 1
    // } else {
     //   get_sum_recursive(n - 1) + n
   // }
// }

//fn get_sum(n: i32) -> i32 {
   // (n * n + n) / 2
// }


fn total_handshakes(guests: u64) -> u64 {
    let mut th = 0;

    for guest in 2..=guests {
       let n = guest - 1;
       th = th + n;
    };

    th
}


fn total_handshakes_no_loop(guests: u64) -> u64 {
    guests * (guests-1) / 2
}


// fn bacterial_growth(hours: u32) -> u32 {
 // let mut bacteria = 3;

 // for _hour in 1..=hours {
    // bacteria *= 2;
 // };

 // bacteria
// }


// fn bacterial_growth_no_loop(hours: u32) -> u32 {
    // 3 * 2_u32.pow(hours)
// }


fn main() {
    // convert from fahrenheit to celsius
    // fahrenheit_to_celsius(70.0);


    // convert from celsius to fahrenheit
    // let c = 32.0;
    // let f = celsius_to_fahrenheit(c);
    // println!("{c} degrees celsius is: {} degrees fahrenheit", f);


    // nth fib number - recursive
    // let n = 4;
    // let result = fib_recursive(n);
    // println!("The nth fib number is: {}", result);
    

    // get sum of n - recursively
    // let recursive_sum = get_sum_recursive(n);
    // println!("The sum of {n} is: {}", recursive_sum);


    // get sum of n - non-recursively
    // let num = 10;
    // let sum = get_sum(num);
    // println!("The sum of {num} is: {}", sum);

    
    // get total handshakes
    let guests = 100;
    let total_handshakes = total_handshakes(guests);
    println!("Total handshake is: {}", total_handshakes);


    // get total handshakes_no_loop
    let total_handshakes_ = total_handshakes_no_loop(guests);
    println!("Total handshake is: {}", total_handshakes_);

    // bacterial growth
    // let hours = 5;
    // let bacteria = bacterial_growth_no_loop(hours); // bacterial_growth(hours);
    // println!("In {hours} hours, the total number of bacteria will be: {}", bacteria);
}
