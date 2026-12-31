use std::env;
use rust_time_js::DatetimeJS;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 7 {
        eprintln!(
            "Usage: {} <year> <zero-indexed month> <day> <hour> <minute> <second>",
            args[0]
        );
        eprintln!("provided: {}, max 7", args.len());
        return;
    }
    let mut datetime_js = DatetimeJS::now();
    if args.len() == 1 {
        // nothing
    } else {
        // for i in 'ymdhis': print(f'let mut {i} = 0.0;')
        let mut y = 0;
        let mut m = 0;
        let mut d = 1;
        let mut h = 0;
        let mut i = 0;
        let mut s = 0;
        if args.len() == 2 {
            y = args[1].parse().expect("Expected a year");
        }
        if args.len() >= 3 {
            m = args[2].parse().expect("Expected a zero-indexed month");
        }
        if args.len() >= 4 {
            d = args[3].parse().expect("Expected a day of month");
        }
        if args.len() >= 5 {
            h = args[4].parse().expect("Expected an hour");
        }
        if args.len() >= 6 {
            i = args[5].parse().expect("Expected minutes");
        }
        if args.len() >= 7 {
            s = args[6].parse().expect("Expected seconds");
        }
        datetime_js = DatetimeJS::new(y, m, d, h, i, s);
    }

    println!("ISOString: {}", datetime_js.to_string());
    println!("JS_String: {}", datetime_js.to_js_string());
    println!("UTCString: {}", datetime_js.to_js_utc_string());
    println!("DateString: {}", datetime_js.to_js_date_string());
    println!("TimeString: {}", datetime_js.to_js_time_string());
}
