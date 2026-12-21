use std::io;

fn main() {
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");
    println!("Swim Celebrator 🏊 🌊 🏆");
    println!("Hi, by Coach Ferris 🦀");
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");

    let mut races = 0;
    let mut best = 0.0;
    loop {
        println!("➡️ Please input your distance");
        let mut distance = String::new();
        io::stdin()
            .read_line(&mut distance)
            .expect("Failed to read line");
        is_quit(&distance);
        let distance: u32 = match distance.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let real = [25, 50, 100, 200, 400, 800, 1500];
        if !real.contains(&distance) {
            println!("📣📋 Coach Ferris 🦀 says that's not a real distance");
            continue;
        }
        println!();
        let event = loop {
            println!(
                "🏊 Please input your stroke (breaststroke/freestyle/backstroke/butterfly/IM)"
            );
            let mut stroke = String::new();
            io::stdin()
                .read_line(&mut stroke)
                .expect("Failed to read line");
            is_quit(&stroke);
            let stroke: String = match stroke.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            let stroke: String = stroke.to_lowercase();
            println!();

            let event = format!("{distance} {stroke}");

            if stroke == "breaststroke"
                || stroke == "brst"
                || stroke == "breast"
                || stroke == "breastroke"
            {
                println!("🏊 Your event is {event}");
                println!();
                println!(
                    "📣📋 Coach Ferris 🦀 says: 🐸Kick hard. explosive pull breaststroke is all about the timing pull.kick.glide"
                );
                break event;
            } else if stroke == "backstroke" || stroke == "back" {
                println!("🏊 Your event is {event}");
                println!();
                println!(
                    "📣📋 Coach Ferris 🦀 says: 🔙Kick short and snappy. powerful pull. head steady. max effort "
                );
                break event;
            } else if stroke == "freestyle" || stroke == "free" {
                println!("🏊 Your event is {event}");
                println!();
                println!(
                    "📣📋 Coach Ferris 🦀 says: ⚡ Kick mad, fast, short and snappy. powerful pull. head steady. don't breathe"
                );
                break event;
            } else if stroke == "butterfly" || stroke == "fly" {
                println!("🏊 Your event is {event}");
                println!();
                println!(
                    "📣📋 Coach Ferris 🦀 says: 🦋 Kick from your chest. long breakout. rhythmic pull. steady breathing pattern"
                );
                break event;
            } else if stroke == "im" || stroke == "individual medley" {
                println!("🏊 Your event is {event}");
                println!();
                println!(
                    "📣📋 Coach Ferris 🦀 says: 🔄️ Rhythmic fly. steady back. powerful breast. explosive free"
                );
                break event;
            } else {
                println!("📣📋 Coach Ferris 🦀 says: That's not a stroke that exists!");
                println!("{}", "=".repeat(100));
                continue;
            }
        };
        let (pb_text, pb) = loop {
            println!();
            println!("💯 Please input your PB");
            let mut pb = String::new();
            io::stdin().read_line(&mut pb).expect("Failed to read line");
            is_quit(&pb);
            let pb_text = pb.trim().to_string();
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
            if pb <= 0.0 {
                continue;
            } else {
                break (pb_text, pb);
            }
        };
        println!();
        println!("💯 Your PB for {event} is {pb_text}");

        let (time_text, time) = loop {
            println!();
            println!("⏱️ Please input your time at the race");
            let mut time = String::new();
            io::stdin()
                .read_line(&mut time)
                .expect("Failed to read line");
            is_quit(&time);
            let time_text = time.trim().to_string();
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
            if time <= 0.0 {
                continue;
            } else {
                break (time_text, time);
            }
        };

        let diff = pb - time;
        let gap = diff.abs();
        let mins = (gap / 60.0) as u32;
        let secs = gap - (mins as f32 * 60.0);
        let slow = time - pb;
        println!();
        if time == pb {
            println!(
                "Congrats, try a teeny bit harder next time to smash your pb you were exactly on you pb 😊🤏, your time was {time_text}."
            );
        }
        if time > pb {
            println!(
                "Go back home and try again 😣🐌, your time was {time_text} you were slower by {slow} seconds."
            );
        }
        if time < pb {
            best = time;
            println!(
                "You broke your PB, your time was {time_text} and you beat your old pb by {mins}:{secs:05.2} 💯🎉"
            );
        }

        let result = if pb == time {
            "Same as PB 🎯"
        } else if pb < time {
            "Slower 🐢"
        } else {
            "New PB! 🥇"
        };
        let percent = diff / pb * 100.0;

        let lengths = distance as f32 / 25.0;
        let pace = time / lengths;
        races += 1;
        println!();
        println!("-------------");
        println!("Report Card for race number {races} by Coach Ferris 🦀");
        println!("🏊 Event: {event}");
        println!("⭐ Pb: {pb_text}");
        println!("⏱️ Time: {time_text}");
        println!("📊 Result: {result}");
        println!("⚡ Speed-swing: {percent:.2}%");
        println!("🐬 Pace per 25: {pace:.2}s");
        if best == 0.0 {
            println!("🏅 Best this session: none yet");
        } else {
            println!("🏅 Best this session: {best:.2}s ");
        }
        println!("-------------");
        println!();

        println!("Do you want to do it again(yes/no)");
        let mut repeat = String::new();
        io::stdin()
            .read_line(&mut repeat)
            .expect("Failed to read line");
        is_quit(&repeat);
        let repeat: String = match repeat.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let repeat: String = repeat.to_lowercase();

        if repeat == "yes" {
            println!("🏊🏊 Let's do it again 🦀");
            println!("{}", "=".repeat(100));
            continue;
        } else {
            println!("👋🦀 Bye race well!");
            println!("{}", "=".repeat(100));
            break;
        }
    }
}

fn is_quit(text: &str) {
    if text.trim().to_lowercase() == "q" {
        println!("👋🦀 Bye race well!");
        std::process::exit(0);
    }
}
