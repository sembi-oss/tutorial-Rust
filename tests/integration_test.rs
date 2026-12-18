//mod adder;
//extern crate divider;
//extern crate adder;
//use super::divider;
//use super::adder;
//use crate::adder::add;

use MainTests::adder;
use MainTests::divider;

#[test]
fn test_add() {
    assert_eq!(adder::add(3, 2), 5);
    //assert_eq!(3+2, 5);
}

#[test]
fn test_divide() {
    assert_eq!(divider::divide_non_zero_result(10, 2), 5);
}