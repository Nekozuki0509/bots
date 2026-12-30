use nekobus::{Refusal, Rpc, Shared};
use serde::{Deserialize, Serialize};

use crate::service::Service;

#[derive(Debug, Clone, Serialize, Deserialize, Shared)]
pub struct Account {
    pub balance: u64,
    pub debt: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Refusal)]
pub enum Refusal {
    AlreadyExists,
    NotFound,
    NotEnoughBalance { balance: u64 },
    TooMuchDebt { limit: u64, debt: u64, rate: u64 },
    OverPayment { debt: u64 },
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct MakeAccount {
    pub id: String,
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct GetAccount {
    pub id: String,
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct Deposit {
    pub id: String,
    pub amount: u64,
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct Withdraw {
    pub id: String,
    pub amount: u64,
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct Borrow {
    pub id: String,
    pub amount: u64,
}

#[derive(Serialize, Deserialize, Rpc)]
#[rpc(Service::Bank -> Result<Account, Refusal>)]
pub struct Repay {
    pub id: String,
    pub amount: u64,
}
