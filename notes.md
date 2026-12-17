# Rust Tutorials

Before rust or any of its utilities can be used, they must be installed. The utilities are usually installed when the rust compiler is installed.

---

## Overview

I would say that, the goal of Rust is to give programmers safe, manual-level control over memory without compromising on execution speed or coding ergonomics. It uses immutability by default and ownership rules to prevent bugs and data races, while features like shadowing keep code clean during type transformations. To manage the learning curve, Rust borrows familiar syntax for typing, structs, and methods, pairing low-level capabilities like pointers with a strict, helpful compiler that catches memory errors before the program ever runs.   

---

## Creating a rust project

A rust project can either be manually created or created using the cargo utility command. 

* Using the cargo utility: This creates the framework for starting a rust project. The framework consists of the root directory with a single file - Cargo.toml - and a src directory that contains a main.rs file. Inside the src directory is where all the source code is stored and outside of that directory is where everything else not related to the code is stored. Creating a project using cargo:

```rust
    cargo new project_name
``` 

The cargo utility is also a build tool. It bundles the rust program and compiles everything to create a single binary file.

```rust
    cargo build
``` 

Other cargo commands include:

* run: This command builds and runs the binary file. However, if there are no changes in the code, the command skips compilation and runs the binary file. If there are changes, however, the command compiles first and then runs the binary file.

```rust
    cargo run
```

* check: Checks if the compilation was successful but does not create a binary file. This is great for testing during development. As code is written, it is recommended to always check the code before continuing to avoid having to trace a bug in massive code.

```rust
    cargo check
```

### Cargo flags

* vcs=git: Tells cargo to setup the project and initialize git even though git is already initialized in the directory the new project is being setup.
* --release: Used to set create a final binary file for production. This allows cargo add some optimizations to the binary file to make it more efficient but it slows down build process.

---

## Command to run a simple rust code

Rust is an ahead-of-time compile language; i.e. It does not compile at runtime instead it has to be compiled first before it can run. The following command compiles a rust program: 

```rust
    rustc file_name
```

This compiles and creates a binary file which is run using:

```rust
     ./file_name
```

---

## Rust keywords

* let: used to declare a vriable // let var = 5;
* mut: used to make declare a mutable variable // let mut var = 5;
* use: a directive used to add types from the rust library into the prelude (code in the prelude are imported into the module before compilation) // use std::io;
* fn: declares a function // fn main() {...}
* for, while, loop: used to implement a code repition // loop {...}, for variable_name in variable_list {...} OR for variable_name in (range) {...}, while condition {...}
* break: used to break out of a loop // loop { Oderering::Less => { println!(); break }}
* match: synonymous to the switch statement in other programming languages which takes an expression, groups different options and runs the option that matches the result of the expression. 
* return: returns a value to its caller and must be used in a function.
* if/else: used to make a decisions

---

## Operators

1. comparison
    * == equal to
    * != not equal to
    * <= less than or equal to
    * >= greater than or equal to
    * > greater than
    * < less than

2. Arithmetic
    * + addition
    * - subtraction
    * * multiplication
    * / division
    * % modulus

3. Shorthand
    * += add and assign
    * *= mulitply and assign
    * -= minus and assign
    * /= divide and assign
    * %= return remainder and assign

4. Grouping
    * () holds a set of data together, and change precedence
    * [] computed member

5. Memory
    * & reference - get memory address
    * * pointer - go to a memory address 

## Expressions and statements

An expression in programming is an instruction that produces a result while the opposite is true for a statement. In other programming languages, an expression is also a statement but a statement is not an expression and they both end with a semi-colon. In rust, there are some nuances; an expression in rust does not end with a semi-colon, however, when a semi-colon is added to an expression, it becomes a statement. Also, variable initialization is not considered an expression in rust like other programming lanaguages; so this type of code: let a = b = c = 10; will result in an error. Statements in rust on the other hand, remains the same as it is with other programming languages.    

---

## Data types in rust

There are 2 categories of data types in rust; scalar types and compound types.

* Scalar types: Scalar data type are single values e.g. 1, 2, 'c', 19.4, true. The values can not be mutated; each value is a single whole. Here is a list of these data types:
1. Integer types: Integer values are whole numbers that can be nagative or positive. The types used to represent an integer includes: 
    - i8 & u8
    - i16 & u16
    - i32 & u32
    - i64 & u64
    - i128 & u128
    - isize & usize. 
The 'i' represents a signed integer while the 'u' represents an unsigned intger. Signed and unsigned intgers means that the value can either be negative (-) or (+) or the value can only b positive, respectively. However, the number that follows the character represents the size of memory - in bits - required to store the value. Lastly, the 'size' indicates that the size should be determined by the architecture of the system the code is run. It makes allocating memory space for integer values more dynamic.

2. Floating point types: These are number values with decimals e.g. 10.1, 19.4, 3.17453620. In rust, a floating point value can be stored either with 32bits or 64bits memory space which is represented using f32 or f64.

Note: When working with numbers, there is a problem of overflow; meaning that the number is more than the required space in memory. This is leads to data being truncated which then leads to logical errors; inaccurate data being output by the system. To avoid this, it is recommended to use floating point data types for mathematical operations that might need more memory space to hold the result.
```rust
    // no truncaion

    let num1: f32 = 5.0;
    let num2: f32 = 7.0;

    println!("{}", num1 / num2); // output 0.71428573;
```   

```rust
    // data will be truncated. everything after the decimal point will be lost
    
    let num1 = 5;
    let num2 = 7;

    println!("{}", num / num2); // output 0;
```

3. Boolean type: Boolean value can either true or false and it is represented with as bool.
```rust
    let y = true;
    let x: bool = false; // using the explicit bool type
```

4. Character type: The character type represents a single character and it takes up 4 bytes (32 bits) of memory space. Character values are wrapped in single quotes just like in the C programming language.
```rust
    let val = 'c'; // infer type
    let another_val: char = 'B'; // explicit use of the char type
```

* Compound types: Compound types are used to group values. Rust has 2 categories of compound types:
1. Tuples: A tuple is a non-changing fixed size, collection of values with different data types.
```rust 
    let tup: (i32, char, f32, bool) = (5, 'c', 19.0, true); // explicit use of the tuple data type
    let tup = (5, 'c', 19.0, true);
```

```rust
    let tup: (i32, bool) = (10, false);
    
    // destructuring a tuple
    (a, b) = tup;
    println!("{} {}", a, b);
```

```rust 
    let tup = (10, 20, 'c');
    tup.1 = 3.5;
    
    println!("{}", tup.1); // error: cannot assign to tup.1 as tup is not declared as mutable
```

Note: Tuples can be without values; in such cases the tuple is known as a unit.

2. Arrays: Arrays like a tuple are fixed size but unlike a tuple their values must be of the same data type. Arrays are added into stack memory and can be initialized in 2 different ways: 
```rust
    let arr = [1, 2, 3, 4, 5];
    let arr: [i32; 5] = [1, 2, 3, 4, 5]; // explicitly adding the array type
    
    OR

    let arr = [3; 5]; // this will insert the value 3 into all 5 slots in the array. 
```

Accessing a variable in rust is much like accessing an array in javascript; i.e. the variable name joined with square brackets and the index of the element outputs the value in that spot.
```rust
    let var_one = arr[0]; // ouput: 1
    let var_two = arr[1]; // output: 2
```
 
---
 
## Variables in rust

In rust, variables are immutable at default. However, they can be made to be mutuable by using the 'mut' keyword. There is a type of variable that is always immutable; that variable is called a constant variable. When 'mut' is added to a constant variable to make it mutable, it throws an error. A constant variable must also have a type else rust will throw an error during compilation. 

```rust
    const IMMUTABLE: u32 = 40;
    const mut IMMUTABLE: u32 = 40; // error
    const IMMUTABLE - 40 // error
``` 

### Shadowing

Allows 2 variables share the same name but have different values. This concept might look like referencing under the hood but it isn't. Each variable has it's own memory and data type but rust binds them together for better control of both memory spaces. If both variables are within the same scope, the most recent variable takes precedence. Example:
```rust
    let var = 20;
    let var = 30;

    println!("{}", var); // output: 30
```

But if they are in different scope, the value of either of the variable will be dependent on the operation carried out on it within its current scope. Here's an example:
```rust
    let var = 30;
    let var = var + 30;
    
    {
        let var = var * 2;
        println!({}, var); // output 120
    }

    println!({}, var); // output 60
```

Note: When a variable is shadowed, that variable does not need to be mutable. Rust emits a warning message after compilation recommending the removal of 'mut' from the shadowed variable. 

```rust
    let mut var = 30;
    let var = 20;

    // result: warning: variable does not need to be mutable.
```

This does not mean that the code will not run and produce the right result, it simply means that the a mutable variable can be shadowed but rust does not recommend it. Finally, mutability means changing the variables value but not its data type. When the data type of a variable is changed an error message will be thrown. The below example shows a change in the data type of the variable var. The var variable is expected to hold a string value but when it is mutated, it is given a number value which will error out during compilation.

```rust
    let mut var = "   ";
    var = var.len();

    println!("{}", var); // error: mismatched type
```

---

## Functions

Functions in rust work the same as functions in other programming languages. The nuances are the syntax

---

## Control flows

This is how computers make decisions and how it stays doing the samething over and over also called a loop. These are the 2 control flow methods in computing. The decision making method is implemented using if/else and if/else if/else keywords while the loop is implemented using the loop, while, and for keywords. Both methods are similar in that they require expressions and the result of the expression must be of boolean type for their code block to run.
```rust
    let num = 3;
    
    if num {
        println!("{}", num); // error: mismatched types 
    }
```

The code above will return an error as rust expects the expression to return a boolean value but the expression num which has an int (3) as it's value will not be coerced be true or false, thereby causing a type mismatch and producing an error. The correct syntax would be:
```rust 
    let num = 3;
    
    if num > 0 {
        println!("{}", num);
    } else {
        println!("{}, is lesser",  num);
    }
```

In rust, code blocks are also expressions so they can be used to initialize variables. However, in an if/else statement which is treated as a single unit, the data type of the result in each code block must be the same when it is being used to initialize a variable. This is because, rust needs to know the data type of the variable at compile time not at runtime. 
```rust
    let num = 5;

    let result = if num == 4 { 0 } else { num };
```
 
As mentioned earlier, there is also an else if keyword that can be added to the if statement to extend the branches/options. No matter how many branches an if statement might have, only the code block of the first expression to return true will run.
```rust
    let num = 4;
    
    if num < 10 {
        println!("True!");
    } else if num == 4 {
        println!("{}", num);
    } else {
        println!("Not a number");
    }
```     

Both the first and second statemenets are true but the first code block alone will be executed. Moving awat from the if/else/else if statements, there is the loop control flow. When a bloc code keeps running, it is called a loop.   

---

## Features of rust

### Ownership: Freeing up memory without leaving a bug or causing an error is the problem ownership solves; it is how rust determines which data and variable remains in memory. In programming, values are either passed by value (copied) or passed by reference (pointer) to a variable. Variables hold data and the data can also be changed when the *mut* keyword is added as a qualifier. This phenomenon is very powerful yet, can cause alot of problems in memory if not managed properly. Rust handles this by ensuring strict ownership and tracking where ownership changes. There are 3 factors that determines whether or not a variable or data remains accessible in memory:
* Out of scope: When a variable is out of scope, it will no longer be accessible. Rust will ensure that the memory space gets cleaned up.
```rust
    {
        let x = 5;
        let y = x;
    } // at this point, rust calls the drop function for cleanup
```

* Share memory address: This means that 2 variables point to the same memory address. When this happens the second variable will be the only active variable that can be used to access the data.
```rust
    let x = String::from("Hello World!"); // Created in the heap. Owns the value at first
    let y = x; // Holds the address of the first byte in the heap. Ownership moves to this variable
```

* Change of variable value: When the value of a variable changes from one value to another (this is at the heap level) the previous value's memory space is cleaned up.
```rust
let mut x = String::from("Thank you!");
x = String::from("Gracias!");
println!("{}", x); // output: Gracias!
```

Here's how the above code will be compiled and run: during compilation, rust's compiler will go through the code and figure out where the scope of a variable ends. Once found, it will add the **drop** just at the end of that variables scope so that it can be called at runtime for clean up.

In summary, ownership is how the rust compiler knows which variable to invalidate to prevent **double free errors** and where to place the memory cleanup function - *drop* - during compilation so that it can called implicitly for clean up during runtime. A change in ownership occurs when a value in the heap gets re-assigned to another variable or in the case of a function, when it is passed as an argument. The previous variable (owner) will become invalid and the new variable will become the new owner of that value while a break in ownership is when a value in heap memory gets disconnected from a variable and that variable starts pointing to another value in the heap. The clean up function will be called to clean up the previous value. A very important rust rule to remember is, there can be only one owner of a value. This is how rust prevents double free errors and manages memory efficiently.

---

### References: This is how transferring of ownership is controlled in rust. Instead of moving ownership, a reference is used to access values owned by another variable.
```rust
    // without using a reference
    fn main() {
        let str = String::from("Hello!");
        let (s, len) = calculate_str_len(str); // ownership of the String value has been moved to the function's stack making `str` invalid.
        println!("The length of {} is: {}", s, len); // without using a reference the argument needs to be returned to maintain access to String value 
    }
    
    fn calculate_str_len(s: String) -> (String, usize) {
        let len = s.len();
        (s, len) 
    }
```

```rust
    // with reference
    fn main() {
        let str = String::from("Hello!");
        let len = calculate_str_len(s: &String); // ownership of the String value remains with `str`.
        println!("The length of {} is: {}", str, len); // with referencing the argument need not be returned. The function will use the reference to read thevalue from its owner. 
    }
    
    fn calculate_str_len(s: &String) -> usize {
        let len = s.len();
        len
    }
```

Another name for referencing in rust is *borrowing*. When a variable references another, it is called seen as the variable borrowing from another variable and just like every other variable, a referecing variable is not mutable by default; meaning that a reference can not mutate the variable it is borrowing from until it is declared as a *mutable reference*.
