docker compose -f 'docker-compose.yaml' up -d --build
sqlx database create
sqlx migrate run