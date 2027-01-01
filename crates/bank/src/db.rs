use common::{
    common::bank::{self, Borrow, Deposit, GetAccount, MakeAccount, Refusal, Repay, Withdraw},
    service::PROJECT,
};
use nekobus::{Answer, Service, Share};
use nekobus_db::{Database, ServeTx, Table, Tx, record};

pub const DEBT_RATE: u64 = 110;
const INIT_BALANCE: u64 = 10_000;
const MAX_DEBT: u64 = 33_000;

static DB: Database = Database::new().table::<Account>();
static ACCOUNTS: Table<Account> = Table::new(&DB);

#[record]
#[derive(Debug, Clone, Default, Share)]
#[share(bank::Account)]
pub struct Account {
    #[key]
    pub id: String,
    pub balance: u64,
    pub debt: u64,
}

impl Account {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            balance: INIT_BALANCE,
            debt: 0,
        }
    }
}

pub async fn register(service: &mut Service) -> anyhow::Result<()> {
    DB.connect(PROJECT, service.name()).await?;
    service
        .serve_tx(&DB, make_account)
        .serve_tx(&DB, get_account)
        .serve_tx(&DB, deposit)
        .serve_tx(&DB, withdraw)
        .serve_tx(&DB, borrow)
        .serve_tx(&DB, repay);

    Ok(())
}

async fn make_account(tx: &Tx, req: MakeAccount) -> Answer<Account, Refusal> {
    let accounts = ACCOUNTS.on(tx);
    if accounts.get(&req.id).await?.is_some() {
        Err(Refusal::already_exists())
    } else {
        Ok(accounts.create(Account::new(&req.id)).await?)
    }
}

async fn get_account(tx: &Tx, req: GetAccount) -> Answer<Account, Refusal> {
    ACCOUNTS
        .on(tx)
        .get(&req.id)
        .await?
        .ok_or(Refusal::not_found())
}

async fn deposit(tx: &Tx, req: Deposit) -> Answer<Account, Refusal> {
    let mut account = get_account(tx, GetAccount { id: req.id.clone() }).await?;
    account.balance += req.amount;
    Ok(ACCOUNTS.on(tx).put(account).await?)
}

async fn withdraw(tx: &Tx, req: Withdraw) -> Answer<Account, Refusal> {
    let mut account = get_account(tx, GetAccount { id: req.id.clone() }).await?;
    if account.balance < req.amount {
        Err(Refusal::not_enough_balance(account.balance))
    } else {
        account.balance -= req.amount;
        Ok(ACCOUNTS.on(tx).put(account).await?)
    }
}

async fn borrow(tx: &Tx, req: Borrow) -> Answer<Account, Refusal> {
    let mut account = get_account(tx, GetAccount { id: req.id.clone() }).await?;
    let debt = account
        .debt
        .saturating_add(req.amount.saturating_mul(DEBT_RATE).div_ceil(100));
    if debt > MAX_DEBT {
        Err(Refusal::too_much_debt(MAX_DEBT, account.debt, DEBT_RATE))
    } else {
        account.balance += req.amount;
        account.debt = debt;

        Ok(ACCOUNTS.on(tx).put(account).await?)
    }
}

async fn repay(tx: &Tx, req: Repay) -> Answer<Account, Refusal> {
    let mut account = get_account(tx, GetAccount { id: req.id.clone() }).await?;
    if account.debt < req.amount {
        Err(Refusal::over_payment(account.debt))
    } else if account.balance < req.amount {
        Err(Refusal::not_enough_balance(account.balance))
    } else {
        account.balance -= req.amount;
        account.debt -= req.amount;

        Ok(ACCOUNTS.on(tx).put(account).await?)
    }
}
