docker compose -f 'docker-compose.yaml' up -d --build
sqlx database drop -y
docker compose down --volumes