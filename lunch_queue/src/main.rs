//  
// #[derive(Clone)]


 #[derive(Debug)]
pub struct Queue {
    pub node: Link,
    pub x: Vec<Person>,

}

pub type Link =Option<Box<Person>>;
 

#[derive(Debug,Clone)]

 pub struct Person {
    pub discount: i32,
    pub name: String,
}
 
impl Queue {

    pub fn new() -> Queue {

    Queue{
            node:None, 
    
            x:Vec::new(),
    }
    }

    pub fn glb(&mut self){

        let  mut link: Link=None;

        for d in self.x.iter().rev(){
            link=Some(Box::new(
                Person{
                    name:d.name.clone(),
                    discount:d.discount,

                }))

        }

            self.node=link;



    }



    pub fn add(&mut self, name: String, discount: i32) {
        self.x.insert(0,Person{name,discount});
        self.glb()
    }



    pub fn invert_queue(&mut self) {
        
            self.x.reverse();
            self.glb();

    }


    pub fn rm(&mut self) -> Option<(String, i32)> {
        self.x.pop();
        self.glb();
        // Some(())
        // Some(allo)
        None

    }

    pub fn search(&self, name: &str) -> Option<(String, i32)> {




        for i in &self.x{
            if i.name==name{
 
        return Some((i.name.clone(),i.discount));
            };
        }
        // Some(())
        None


    }
}

 
 