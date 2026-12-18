use std::io;

fn main() {
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");
    println!("Swim Celebrator 🏊 🌊 🏆");
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");
    loop {
        println!("---------------------------------");
        println!("Please input your distance");
        let mut distance = String::new();
        io::stdin()
            .read_line(&mut distance)
            .expect("Failed to read line");
        let distance: String = match distance.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!();
        println!("Please input your stroke (breaststroke/freestyle/backstroke/butterfly/IM)");
        let mut stroke = String::new();
        io::stdin()
            .read_line(&mut stroke)
            .expect("Failed to read line");
        let stroke: String = match stroke.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let stroke: String = stroke.to_lowercase();
        println!();
        println!("Your event is {distance} {stroke}");

        let event = distance.clone() + " " + &stroke;

        println!();
        if stroke == "breaststroke"
            || stroke == "brst"
            || stroke == "breast"
            || stroke == "breastroke"
        {
            println!(
                "📣📋 Coach Ferris 🦀 says: 🐸Kick hard. explosive pull breaststroke is all about the timing pull.kick.glide"
            );
        } else if stroke == "backstroke" || stroke == "back" {
            println!(
                "📣📋 Coach Ferris 🦀 says: 🔙Kick short and snappy. powerful pull. head steady. max effort "
            );
        } else if stroke == "freestyle" || stroke == "free" {
            println!(
                "📣📋 Coach Ferris 🦀 says: ⚡ Kick mad, fast, short and snappy. powerful pull. head steady. don't breathe"
            );
        } else if stroke == "butterfly" || stroke == "fly" {
            println!(
                "📣📋 Coach Ferris 🦀 says: 🦋 Kick from your chest. long breakout. rhythmic pull. steady breathing pattern"
            );
        } else if stroke == "im" || stroke == "individual medley" {
            println!(
                "📣📋Coach Ferris 🦀 says: 🔄️ Rhythmic fly. steady back. powerful breast. explosive free"
            );
        } else {
            println!("📣📋Coach Ferris 🦀 says: That's not a stroke that exists!");
            break;
        }
        println!();
        println!("Please input your PB");
        let mut pb = String::new();
        io::stdin().read_line(&mut pb).expect("Failed to read line");
        let pb_text = pb.trim();
        let pb: f32 = if pb_text.contains(":") {
            let pb_parts: Vec<&str> = pb_text.split(':').collect();
            let pb_mins: f32 = match pb_parts[0].parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            let pb_secs: f32 = match pb_parts[1].parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            pb_mins * 60.0 + pb_secs
        } else {
            match pb.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            }
        };
        println!();
        println!("Your PB for {event} is {pb_text}");

        println!();
        println!("Please input your time at the race");
        let mut time = String::new();
        io::stdin()
            .read_line(&mut time)
            .expect("Failed to read line");

        let time_text = time.trim();
        let time: f32 = if time_text.contains(":") {
            let time_parts: Vec<&str> = time_text.split(':').collect();
            let time_mins: f32 = match time_parts[0].parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            let time_secs: f32 = match time_parts[1].parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            time_mins * 60.0 + time_secs
        } else {
            match time.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            }
        };

        println!();
        if time == pb {
            println!(
                "Congrats, try a teeny bit harder next time to smash your pb😊🤏, your time was {time_text}."
            );
        }
        if time > pb {
            println!("Go back home and try again😣🐌, your time was {time_text}.");
        }
        if time < pb {
            let diff = pb - time;
            println!(
                "You broke your PB, your time was {time_text} and you beat your old pb by {diff:.2} seconds💯🎉"
            );
        }

        let result = if pb == time {
            "Same as PB 🎯"
        } else if pb < time {
            "Slower 🐢"
        } else {
            "New PB! 🥇"
        };
        println!();
        println!("-------------");
        println!("event: {event}");
        println!("pb: {pb_text}");
        println!("time: {time_text}");
        println!("result: {result}");
        println!("-------------");
        println!();

        println!("Do you want to do it again(yes/no)");
        let mut repeat = String::new();
        io::stdin()
            .read_line(&mut repeat)
            .expect("Failed to read line");
        let repeat: String = match repeat.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let repeat: String = repeat.to_lowercase();

        println!("-----------------------------------------");
        if repeat == "yes" {
            println!("🏊🏊 Let's do it again");
            continue;
        } else {
            println!("👋 Bye race well!");
            break;
        }
    }
}
