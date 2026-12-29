// Nobody runs this. It's only looked at.
mod checkout; // takes an order and has it paid
mod stock;

const PAYMENTS: &str = "https://api.stripe.com/v1/charges";

fn main() {
    panic!("this was run");
}
