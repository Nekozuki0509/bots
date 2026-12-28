-- root で一度だけ実行する。モジュールを足したら、DATABASE と USER を足す。
-- パスワードは実行前に変え、同じ値を env/<module>.env に書く。
DEFINE NAMESPACE IF NOT EXISTS bots;
USE NS bots;

DEFINE DATABASE IF NOT EXISTS example;
USE DB example;
DEFINE USER IF NOT EXISTS example ON DATABASE PASSWORD 'change-me' ROLES EDITOR;
