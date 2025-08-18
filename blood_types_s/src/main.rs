 #[derive(Debug, PartialEq, Eq, Clone, PartialOrd, Ord)]
pub enum Antigen {
      A,
      AB,
     B,
     O,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum RhFactor {
      Positive,
      Negative,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl BloodType {
    pub fn can_receive_from(&self, other: &Self) -> bool {
        self.donors().contains(other) 

    }

    pub fn donors(&self) -> Vec<Self> {
        Self::typs().into_iter().filter(|b| Self::is_comp(b , self)).collect()
    }

    pub fn recipients(&self) -> Vec<Self> {
        Self::typs().into_iter().filter(|b| Self::is_comp(self, b)).collect()
    }

   pub fn typs() ->  Vec<Self> {
  use crate::RhFactor::*;
        use crate::Antigen::*;     


        vec![
        Self { antigen: A, rh_factor: Positive },
        Self { antigen: A, rh_factor: Negative },

        Self { antigen: AB, rh_factor: Positive },
        Self { antigen: AB, rh_factor: Negative },

        Self { antigen: B, rh_factor: Positive },
        Self { antigen: B, rh_factor: Negative },

        Self { antigen: O, rh_factor: Positive },
        Self { antigen: O, rh_factor: Negative },

        ]

    }


   pub fn is_comp(donor : &BloodType , recipient :  &BloodType  )-> bool {
     use crate::RhFactor::*;
        use crate::Antigen::*;     



        if donor.rh_factor == Positive && recipient.rh_factor == Negative {
            return false
        }


        match donor.antigen {
             
            O => true , 
            A => recipient.antigen == A  || recipient.antigen == AB ,
            B => recipient.antigen == B || recipient.antigen == AB ,
            AB => recipient.antigen == AB
        }


    }


}



 