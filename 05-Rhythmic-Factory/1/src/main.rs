use std::fs::File;
use std::io::Read;
use std::collections::HashSet;

#[derive(Debug)]
enum Button {
    Append{x : u64},
    Multiply{x : u64},
    Divide{x : u64},
    Replace{x : u64, y : u64},
    Octal,
    Bksp,
}

fn button_operation(number : u64, button : &Button) -> u64 {
    return match button {
        Button::Append{x}     => format!("{number}{x}").parse::<u64>().unwrap(),
        Button::Multiply{x}   => number*x,
        Button::Divide{x}     => number/x,
        Button::Replace{x, y} => format!("{number}").replace(&format!("{x}"), &format!("{y}")).parse::<u64>().unwrap(),
        Button::Octal         => format!("{number:o}").parse::<u64>().unwrap(),
        Button::Bksp          => {if number < 10 { 0 } else {let s = format!("{number}"); s[..s.len()-1].parse::<u64>().unwrap()}}
    }
}

fn main() {
    let output;
    let mut file = File::open("../input").unwrap();
    let mut r = String::new();
    file.read_to_string(&mut r).unwrap();
    let mut buttons = Vec::<Button>::new(); 
    //println!("{r}");
    for button in r.split(&['[', ']', ' '][..]).filter(|s| !s.is_empty()) {
        //print!("[{button:?}] ");
        match button.chars().next().unwrap() {
            '0'..='9' => {
                match button.find('-') {
                    Some(pos) => buttons.push(Button::Replace { x: button[0..pos].parse::<u64>().unwrap(), y: button[pos+2..].parse::<u64>().unwrap() }),
                    None      =>      buttons.push(Button::Append{x : button.parse::<u64>().unwrap()})
                }
            },
            'o'     => buttons.push(Button::Octal),
            'b'     => buttons.push(Button::Bksp),
            '*'     => buttons.push(Button::Multiply { x: button.get(1..).unwrap().parse::<u64>().unwrap() }),
            '/'     => buttons.push(Button::Divide{ x: button.get(1..).unwrap().parse::<u64>().unwrap() }),
            '\n'    => {},
             c      => panic!("Unexpected character: ({c:?})")
        }
    }
    //println!();
    buttons.push(Button::Multiply{x : 1});
    //println!("{buttons:#?}");
    let mut numbers = HashSet::<u64>::new();
    for i in 0..buttons.len() {
        for j in 0..buttons.len() {
            for k in 0..buttons.len() {
                let mut number = 0;
                number = button_operation(number, &buttons[i]);
                number = button_operation(number, &buttons[j]);
                number = button_operation(number, &buttons[k]);
                numbers.insert(number);
                //println!("{number}: {:?} {:?} {:?}", buttons[i], buttons[j], buttons[k]);
            }
        }
    }
    output = numbers.iter().sum::<u64>();
    println!("{output}");
}
