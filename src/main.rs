mod umbrella;
use crate::umbrella::prelude::*;

fn main() {
    // teste do FlakeTypes
    let mid_integer: FlakeTypes = FlakeTypes::Integer(2);

    if let FlakeTypes::Integer(num) = mid_integer {
        println!("{}", num);
    }
}
