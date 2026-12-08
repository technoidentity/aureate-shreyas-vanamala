struct Reminder{
    message:String,
}

impl Reminder{
    fn new(message: String) -> Self {
        Self { message }
    }
}

impl Drop for Reminder{
    fn drop(&mut self){
        println!("Dropping reminder with message: {}", self.message);
    }
}

fn main(){
    let first = Reminder{
        message: String::from("first"),
    };
{
    let second =Reminder {
        message: String::from("second"),
    };
    println!("Inside block");
}
println!("Outside block");
}