-- root で一度だけ実行する。モジュールを足したら、DATABASE と USER を足す。
-- パスワードは実行前に変え、env/<module>.env に次の2つを書く。
--   NEKOBUS_DB_NS=bots
--   NEKOBUS_DB_PASSWORD=(下と同じ値)
DEFINE NAMESPACE IF NOT EXISTS bots;
USE NS bots;

DEFINE DATABASE IF NOT EXISTS example;
USE DB example;
DEFINE USER IF NOT EXISTS example ON DATABASE PASSWORD 'change-me' ROLES EDITOR;
