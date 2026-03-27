#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, Env, Address, Symbol, Vec
};

#[derive(Clone)]
#[contracttype]
pub struct Stream {
    pub sender: Address,
    pub receiver: Address,
    pub total_amount: i128,
    pub withdrawn_amount: i128,
    pub start_time: u64,
    pub end_time: u64,
    pub paused: bool,
    pub paused_at: u64,
}

#[contract]
pub struct StreamingContract;

#[contractimpl]
impl StreamingContract {

    // 📌 Create a new stream
    pub fn create_stream(
        env: Env,
        sender: Address,
        receiver: Address,
        total_amount: i128,
        start_time: u64,
        end_time: u64,
    ) {
        sender.require_auth();

        let stream = Stream {
            sender: sender.clone(),
            receiver,
            total_amount,
            withdrawn_amount: 0,
            start_time,
            end_time,
            paused: false,
            paused_at: 0,
        };

        env.storage().instance().set(&Symbol::short("stream"), &stream);
    }

    // 📌 Calculate how much can be withdrawn
    fn available_amount(env: &Env, stream: &Stream) -> i128 {
        let now = env.ledger().timestamp();

        let effective_time = if now > stream.end_time {
            stream.end_time
        } else {
            now
        };

        let elapsed = effective_time - stream.start_time;
        let total_duration = stream.end_time - stream.start_time;

        let earned = (stream.total_amount * elapsed as i128) / total_duration as i128;

        earned - stream.withdrawn_amount
    }

    // 📌 Withdraw funds
    pub fn withdraw(env: Env, receiver: Address) -> i128 {
        receiver.require_auth();

        let mut stream: Stream = env.storage().instance().get(&Symbol::short("stream")).unwrap();

        if receiver != stream.receiver {
            panic!("Not receiver");
        }

        if stream.paused {
            panic!("Stream is paused");
        }

        let amount = Self::available_amount(&env, &stream);

        if amount <= 0 {
            panic!("Nothing to withdraw");
        }

        stream.withdrawn_amount += amount;

        env.storage().instance().set(&Symbol::short("stream"), &stream);

        amount
    }

    // 📌 Pause stream
    pub fn pause(env: Env, sender: Address) {
        sender.require_auth();

        let mut stream: Stream = env.storage().instance().get(&Symbol::short("stream")).unwrap();

        if sender != stream.sender {
            panic!("Not sender");
        }

        stream.paused = true;
        stream.paused_at = env.ledger().timestamp();

        env.storage().instance().set(&Symbol::short("stream"), &stream);
    }

    // 📌 Resume stream
    pub fn resume(env: Env, sender: Address) {
        sender.require_auth();

        let mut stream: Stream = env.storage().instance().get(&Symbol::short("stream")).unwrap();

        if sender != stream.sender {
            panic!("Not sender");
        }

        if !stream.paused {
            panic!("Not paused");
        }

        let paused_duration = env.ledger().timestamp() - stream.paused_at;

        stream.start_time += paused_duration;
        stream.end_time += paused_duration;

        stream.paused = false;

        env.storage().instance().set(&Symbol::short("stream"), &stream);
    }

    // 📌 Cancel stream
    pub fn cancel(env: Env, sender: Address) {
        sender.require_auth();

        let stream: Stream = env.storage().instance().get(&Symbol::short("stream")).unwrap();

        if sender != stream.sender {
            panic!("Not sender");
        }

        env.storage().instance().remove(&Symbol::short("stream"));
    }

    // 📌 View stream
    pub fn get_stream(env: Env) -> Stream {
        env.storage().instance().get(&Symbol::short("stream")).unwrap()
    }
}