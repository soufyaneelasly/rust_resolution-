
#[derive(Debug, PartialEq, Eq)]
pub struct OfficeWorker {
pub name:String,
pub age :u32,
pub role:WorkerRole,

}

#[derive(Debug, PartialEq, Eq)]
pub enum WorkerRole {

    Admin,
    User,
    Guest,



}

impl From<&str> for OfficeWorker {

   fn from(s:&str)->Self{

        // let splited=s.split(',').collect();
      let splited: Vec<_>=s.split(',').collect();
        OfficeWorker{

            name:splited[0].to_string(),
            age:splited.get(1).unwrap().parse().unwrap(),
            role:WorkerRole::from(*splited.get(2).unwrap()),






        }

    }


}

impl From<&str> for WorkerRole {
fn from(s:&str)->Self{
match s{
"admin" =>WorkerRole::Admin,

"user"=>WorkerRole::User,
_ =>WorkerRole::Guest,

}

}

}

// use office_worker::*;

fn main() {
    println!("New worker: {:?}",
        OfficeWorker::from("Manuel,23,admin"));
    println!("New worker: {:?}",
        OfficeWorker::from("Jean Jacques,44,guest"));
}