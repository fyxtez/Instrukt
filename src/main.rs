use std::{error::Error, io::BufReader, sync::Arc};

use chrono::{Local, NaiveTime};
use tokio::time::{Duration, sleep};

struct Task {
    pub description: String,
    pub start_time: NaiveTime,
    pub end_time: NaiveTime,
    pub is_complete: bool
}

impl Default for Task {
    fn default() -> Self {
        Task {
            description: String::from("Default"),
            start_time: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
            end_time: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
            is_complete: false,
        }
    }
}

impl Task {
    pub fn set_complete(&mut self) {
        self.is_complete = true;
    }
}

#[tokio::main]
async fn main() {
    let mut tasks: Vec<Task> = Vec::new();

    let task_morning_supplemnts = Task {
        description: String::from("Take Morning Supplements"),
        start_time: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        end_time: NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
        ..Default::default()
    };

    let test = Task {
        description: String::from("TEST"),
        start_time: NaiveTime::from_hms_opt(21, 08, 0).unwrap(),
        end_time: NaiveTime::from_hms_opt(21, 10, 0).unwrap(),
        ..Default::default()

    };

    tasks.push(task_morning_supplemnts);
    tasks.push(test);

    println!("Time notifier started!");

    let stream_handle = rodio::OutputStreamBuilder::open_default_stream().unwrap();
    let stream_handle = Arc::new(stream_handle);

    // TODO: Does not to loop if all tasks are complete. In that sense, this should be a thread function like: "Start Scanning Incomplete Task"
    // ran by external thread which has a reset of tasks on a new day and checks if they are complete.
    // thead function should obv. stop when all tasks are done.
     
    loop {
        sleep(Duration::from_secs(2)).await;
        let stream_handle = stream_handle.clone();
        let now = Local::now();
        println!("Current local time: {}", now.format("%Y-%m-%d %H:%M:%S"));

        let now_time = now.time();


        for task in tasks.iter_mut() {
            if task.is_complete {
                continue;
            }
            let stream_handle =stream_handle.clone();
            if now_time >= task.start_time && now_time <= task.end_time {
                println!("It's time to {}", task.description);
                play_sound(String::from("./beep.wav"), stream_handle);
                task.set_complete();
            }
        }
    }
}

pub fn play_sound(file_location: String, stream_handle: Arc<rodio::OutputStream>) {
    tokio::spawn(async move {
        let play_sound_result = play_sound_(file_location, stream_handle);
        match play_sound_result {
            Ok(_) => {}
            Err(e) => {
                dbg!(e);
            }
        }
    });
}

fn play_sound_(
    file_location: String,
    stream_handle: Arc<rodio::OutputStream>,
) -> Result<(), Box<dyn Error>> {
    let mixer = stream_handle.mixer();
    let _beep = {
        let file = std::fs::File::open(file_location)?;
        let sink = rodio::play(mixer, BufReader::new(file))?;
        sink.set_volume(0.2);
        sink
    };
    _beep.sleep_until_end();
    Ok(())
}
