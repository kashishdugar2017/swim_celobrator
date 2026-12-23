use std::io;
use std::{thread, time};

fn main() {
    let one_sec = time::Duration::from_secs(1);
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");
    println!("Swim Celebrator 🏊 🌊 🏆");
    println!("Hi, by Coach Ferris (Type q to quit) 🦀");
    println!("~~~~~~~~~~~~~~~~~~~~~~~~~");
    println!("Hi, Why did the crab never share his PB? - He's shellfish! 🦀");
    println!();

    let mut races = 0;
    let mut best = 0.0;
    let mut pb_break = 0;
    loop {
        println!("➡️ Please input your distance");
        let mut distance = String::new();
        io::stdin()
            .read_line(&mut distance)
            .expect("OOPS🦀! Failed to read line");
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
                .expect("OOPS🦀! Failed to read line");
            is_quit(&stroke);
            let stroke: String = match stroke.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };
            let stroke: String = stroke.to_lowercase();
            println!();

            let event = format!("{distance}m {stroke}");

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
            io::stdin()
                .read_line(&mut pb)
                .expect("OOPS🦀! Failed to read line");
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
                if pb_secs >= 60.0 {
                    println!();
                    println!("📣📋 Coach Ferris 🦀 says a minute only has 60 seconds.");
                    continue;
                }
                pb_mins * 60.0 + pb_secs
            } else {
                match pb.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!();
                        println!("📣📋 Coach Ferris 🦀 says That's not a number!");
                        continue;
                    }
                }
            };
            if pb.is_finite() && pb > 0.0 {
                break (pb_text, pb);
            } else {
                println!();
                println!("📣📋 Coach Ferris 🦀 says that is an impossible time");
                continue;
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
                .expect("OOPS🦀! Failed to read line");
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
                if time_secs >= 60.0 {
                    println!();
                    println!("📣📋 Coach Ferris 🦀 says a minite only has 60 seconds.");
                    continue;
                }
                time_mins * 60.0 + time_secs
            } else {
                match time.trim().parse() {
                    Ok(num) => num,
                    Err(_) => {
                        println!();
                        println!("📣📋 Coach Ferris 🦀 says That's not a number!");
                        continue;
                    }
                }
            };
            if time.is_finite() && time > 0.0 {
                break (time_text, time);
            } else {
                println!();
                println!("📣📋 Coach Ferris 🦀 says that is an imposible time");
                continue;
            }
        };

        let diff = pb - time;
        let gap = diff.abs();
        let mins = (gap / 60.0) as u32;
        let secs = gap - (mins as f32 * 60.0);
        println!();
        if time == pb {
            println!(
                "Congrats, try a teeny bit harder next time to smash your pb you were exactly on you pb 😊🤏, your time was {time_text}."
            );
        }
        if time > pb {
            println!(
                "Go back home and try again 😣🐌, your time was {time_text} you were slower by {mins}:{secs:05.2}"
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
            pb_break += 1;
            "New PB! 🥇"
        };
        let percent = diff / pb * 100.0;
        let medal = if percent > 3.0 {
            "🥇 Gold"
        } else if percent > 1.0 {
            "🥈 Silver"
        } else if percent > 0.0 {
            "🥉 Bronze"
        } else {
            "No medal this time"
        };

        let lengths = distance as f32 / 25.0;
        let pace = time / lengths;
        races += 1;
        println!();
        println!("3");
        thread::sleep(one_sec);
        println!("2");
        thread::sleep(one_sec);
        println!("1");
        thread::sleep(one_sec);
        println!();
        println!("-------------");
        println!("Report Card for race number {races} by Coach Ferris 🦀");
        println!("🏊 Event: {event}");
        println!("⭐ PB: {pb_text}");
        println!("⏱️ Time: {time_text}");
        println!("📊 Result: {result}");
        println!("⚡ Speed-swing: {percent:.2}%");
        println!("🐬 Pace per 25: {pace:.2}s");
        println!("🎉 Pbs broken so far across all races this run: {pb_break}");
        if best == 0.0 {
            println!("🏅 Best this session: none yet");
        } else {
            println!("🏅 Best this session: {best:.2}s ");
        }
        println!("🏅 Medal: {medal}");
        println!("Medals Meaning: 🥇 over 3% faster · 🥈 over 1% faster · 🥉 any new PB");
        println!("-------------");
        println!();

        println!("Do you want to do it again(yes/no)");
        let mut repeat = String::new();
        io::stdin()
            .read_line(&mut repeat)
            .expect("OOPS🦀! Failed to read line");
        is_quit(&repeat);
        let repeat: String = match repeat.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        let repeat: String = repeat.to_lowercase();

        if repeat == "yes" || repeat == "y" {
            println!("🏊🏊 Let's do it again 🦀");
            println!("{}", "=".repeat(100));
            continue;
        } else {
            if pb_break > 0 {
                println!("Bye, Bye 👋🦀 PB-Hunter");
                println!("{}", "=".repeat(100));
                break;
            } else {
                println!("👋🦀 Bye race well!");
                println!("{}", "=".repeat(100));
                break;
            }
        }
    }
}

fn is_quit(text: &str) {
    if text.trim().to_lowercase() == "q" {
        println!("👋🦀 Bye race well!");
        std::process::exit(0);
    }
}
