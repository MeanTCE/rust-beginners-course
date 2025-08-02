mod greetings;
mod meetings;

//use greetings::morning;
//use greetings::evening;

//use greetings::{evening, morning};

use greetings::evening::*;
use greetings::morning::*;

fn main() {
    meetings::hello();
    meetings::goodbye();
    // greetings::morning::good_morning();
    // greetings::evening::good_evening();
    //morning::good_morning();
    //evening::good_evening();

    good_morning();
    good_evening();
}
