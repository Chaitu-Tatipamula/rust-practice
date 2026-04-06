use std::{f32::RADIX, fs, ptr::null};
use std::collections::HashMap;

struct Vehicle {
    _name : String,
    _wheels : i8,
    engine : String
}

#[derive(PartialEq)]
enum Direction{
    North,
    South,
    East,
    West
}

enum Shape {
    Circle(u32),
    Square(u32),
    Rectangle(u32,u32)
}

// Error Handling
enum _Result<T, E> {
    Ok(T),
    Err(E)
}

// Option enum for null handling
enum _Option<T> {
    Some(T),
    None
}
fn main() {
    let mut x = 1;
    x = 5;
    println!("x is {x}");
    let y :i8 = -128;
    let float : f32 = 100.0001;

    for _ in 0..10000 {
        x+=1;
    }
    println!("x = {}", x);

    let boolean : bool = false;
    println!("boolean value is {}", boolean);

    let str : &str = "Hello, World!";
    println!("string value is {str}");

    let correct_str : String = String::from("Hello, World!");
    println!("correct string value is {correct_str}");
    println!{"length of string is {}", correct_str.len()}

    let a_char = correct_str.chars().nth(1000);
    // Pattern matching
    match a_char {
        Some(c) => println!{"a_char is {c}"},
        None => println!{"a_char is not found"}
    };

    //Conditionals and loops

    let a_num = 10;

    if a_num % 2 == 0 {
        println!("a_num is even");
    } else {
        println!("a_num is odd");
    }

    for i in 0..10 {
        println!("i = {}", i);
    }

    let a_sentance : String = String::from("Hello to my, World!");
    let first_word : String = first_word(a_sentance);
    println!{"first words in a sentance is {first_word}"}

    // Ownership demo

    let a_car : String = String::from("I am a BMW");
    let another_car : String = a_car;
    // fails because a_car is already dead and was moved the referencing ptr to another_car
    // println!("a car is {a_car}");

    let initital_ownership = String::from("Iniital");
    // take_ownership(initital_ownership);
    // println!{"{}", initital_ownership};
    
    let passed = passes_ownership(initital_ownership);
    println!("Passed ownership from intital to passed var{}", passed);

    // Borrowing
    let a_owner : String = String::from("I am a owner");
    let a_borrower : &String = &a_owner;
    println!("a car is {a_owner}");

    // mutable referance
    let mut a_var : String = String::from("i think i cant mutate");
    // beleive_immutable(&mut a_var);
    let _another_borrower = &mut a_var;
    // wouldnt allow more than one mutable borrowing nad reflets only when used
    // beleive_immutable(&mut a_var);
    let _third_borrower = &a_var;
    // println!("{_another_borrower}")


    //Structs
    let name = String::from("a name");
    let wheels = 8;
    let engine = String::from("a engine");
    let a_vehicle = Vehicle{
        _name : name,
        _wheels : wheels,
        engine : engine
    };
    println!("{}", a_vehicle.engine);

    // Enums
    let my_direction = Direction::East;
    if my_direction == Direction::North {
        move_around(my_direction)
    }

    let circle = Shape::Circle(10);
    let square = Shape::Square(10);
    let rect = Shape::Rectangle(10, 5);
    println!("are of circle is {}", calculate_area(circle));
    println!("are of square is {}", calculate_area(square));
    println!("are of rectangle is {}", calculate_area(rect));

    error_handling();

    let res = null_handling(String::from("hey hay"));
    match res {
        Some(index) => println!("first a at {}", index),
        None => println!("none pattern")
    }


    // Vectors
   let mut vec = Vec::new();
   vec.push(1);
   vec.push(2);
   vec.push(3);
   vec.push(4);
   vec.push(5);
   vec.push(6);
   vec.push(7);
   vec.push(8);
   vec.push(9);
   vec.push(10);
   println!("vec is {:?}", vec);
   
   let even_vec = even_filter(&vec);
   println!("even_vec after filter {:?}", even_vec);
   println!("vec is {:?}", vec);
   even_fileter_inplace(&mut vec);
   println!("vec after inplace filter {:?}", vec);

   // HashMaps
   let mut hash_map = HashMap::new();
    hash_map.insert("key", "value");
    hash_map.insert("key2", "value2");
    hash_map.insert("key3", "value3");
    hash_map.insert("key4", "value4");

    println!{"hash_map is {:?}", hash_map};

    let first_value = hash_map.get("key");
    match first_value {
      Some(value) => println!{"first value is {}", value},
      None => println!("first value not found")
    }

    let to_group = vec![(String::from("key1"), 1), (String::from("key2"), 2)];
    println!("to_group (vector of tuples) is {:?}", to_group);
    let grouped_hash_map = group_values_by_keys(to_group);
    println!("grouped_hash_map is {:?}", grouped_hash_map);

    // Iterators
    // borrows the variable doesnt transfer ownership (immutable referance)
    let mut to_iterator = vec![1, 2, 3, 4];
    let iterator = to_iterator.iter();
     for to_iterator in iterator {
      println!("to_iterator is {}", to_iterator);
     }
     // iterator just borrows so you still have the original var inplace to use
     println!("to_iterator is {:?}", to_iterator);

    // borrows the variable doesnt transfer ownership (mutable referance)
    let iterator_mut = to_iterator.iter_mut();
     for to_iterator in iterator_mut {
      *to_iterator *= 2;
     }
     // other way to do it using iter.next()
     let mut iterator = to_iterator.iter();
     while let Some(val) = iterator.next() {
        println!("val using iter.next() is {}", val);
      }
      println!("to_iterator after mut iterator is {:?}", to_iterator);
      
      // into_iter() this owns the iterator instead of borrowing so the original var becomes invalid
      let into_iterator = to_iterator.into_iter();
      for val in into_iterator {
         println!{"into_iter {}", val};
      }
      // println!("{:?}", to_iterator);

      // Consuming iterators - these iterators cannot be used once used because it consumes the iterator
      let v1 = vec![1, 2, 3];
      let v1_iter = v1.iter();
      let sum : i32 = v1_iter.sum();
      println!("sum is {}", sum);
      // println!{"cannot use the iterator again (consumed) {:?}", v1_iter};
      
      // Iterator adapters - these adapters doesnt consume but they take the original and change some things from original iterator
      // like using map on an array to add 1 to every element in js
      let v1_iter2 = v1.iter();
      let mapped = v1_iter2.map(|x| x + 1);
      for val in mapped {
         println!{"iterator adapter example (map) {}", val}
      }
      let v1_iter3 = v1.iter();
      let filtered = v1_iter3.filter(|x| *x % 2 == 0);
      for val in filtered {
         println!{"iterator adapter example (filter) {}", val}
      }

      // Asssignment
      let assignment_vec = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
      let assignment_iterator = assignment_vec.iter();
      let assignment_filtered_and_doubled = assignment_iterator.filter(|x| *x %2 != 0).map(|x| x * 2);
      for val in assignment_filtered_and_doubled {
         println!("assignment filtered odd and doubled {}", val);
      }
      
      // we've seen vec -> iter now lets change iter -> vec
      let collect = assignment_vec.iter();
      let result = collect.filter(|x| *x %2 != 0).map(|x| x * 2);
      let result_vector : Vec<i32> = result.collect();
      println!{"colelct iter to a vec {:?}", result_vector};

      // slices
      let mut word = String::from("Hello World!");
      let word2 = &word[0..5];

      // you cannot clear or mutate it since a slice is pointing to a view of original word
      // dangling pointer error if you try to do it which is not possible in rust to encounter
      // word.clear();
      // word.push_str("hey");
      println!("{}", word2);

      let from_function_find = find_first_word(&word);
      println!{"String SLices {}", from_function_find};

}

fn null_handling(s : String) -> Option<usize> {
    for (index, character) in s.chars().enumerate() {
        if character == 'a' {
            return Some(index);
        }
    }
    return None;
}

fn error_handling(){
    let res = fs::read_to_string("main.rs");
    match res {
        Ok(content ) => println!("contents of the file are {}", content),
        Err(error) => println!("Error : {}", error) 
    }

    println!("control reaches here means handled errors gracefully");
}

fn calculate_area(shape : Shape) -> u32 {
    // Pattern matcing
    match shape {
        Shape::Circle(radius) => RADIX * radius * radius,
        Shape::Square(side) =>  side * side,
        Shape::Rectangle(length, bredth) =>  length * bredth,
    }
}

fn move_around(_direction : Direction) {

}

fn beleive_immutable(string : &mut String) -> &mut String {
    string.push_str(" wow i was able to mutate, i thought i couldnt");
    return string;
}

// failure case to persist
fn take_ownership (taken : String) {
    println!("{}", taken);
}

// passes
fn passes_ownership (taken : String) -> String {
    return taken;
}

fn first_word (sentance: String) -> String{
    let mut ans : String = String::from("");
    for char in sentance.chars() {
        ans.push_str(char.to_string().as_str());
        if char == ' ' {
            break;
        }
    }
    return ans;
}

fn find_first_word(word : &String) -> &str {
    let mut index = 0;
    for char in word.chars() {
       if char == ' ' {
          break;
       }
       index += 1;
    }
    return &word[0..index];
 }
 
 fn group_values_by_keys(vec : Vec<(String, i32)>) -> HashMap<String, i32> {
    let mut hash_map_grouped : HashMap<String, i32> = HashMap::new();
    for (key, value) in vec {
       hash_map_grouped.insert(key, value);
    }
    return hash_map_grouped;
 }
 
 fn even_filter(vec: &Vec<i32>) -> Vec<i32> {
    let mut new_vec = Vec::new();
    for i in vec {
       if i % 2 == 0 {
          new_vec.push(*i);
       }
    }
    return new_vec;
 }
 
 fn even_fileter_inplace(vec : &mut Vec<i32>) {
    let mut i = 0;
    while i < vec.len() {
       if vec[i] % 2 != 0 {
          vec.remove(i);
       } else {
          i += 1;
       }
    }
 }
