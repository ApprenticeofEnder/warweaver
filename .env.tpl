# Auth
AUTH_SECRET="op://WarWeaver/warweaver-${APP_ENV:-dev}/auth/secret"

# Cache
CACHE_URL="op://WarWeaver/warweaver-${APP_ENV:-dev}/cache/url"

# Database
DB_USERNAME="op://WarWeaver/warweaver-${APP_ENV:-dev}/database/username"
DB_PASSWORD="op://WarWeaver/warweaver-${APP_ENV:-dev}/database/password"
DB_NAME="op://WarWeaver/warweaver-${APP_ENV:-dev}/database/db_name"
DB_PORT="op://WarWeaver/warweaver-${APP_ENV:-dev}/database/port"
DB_URL="postgres://{{ op://WarWeaver/warweaver-${APP_ENV:-dev}/database/username }}:{{ op://WarWeaver/warweaver-${APP_ENV:-dev}/database/password }}@{{ op://WarWeaver/warweaver-${APP_ENV:-dev}/database/host }}:{{ op://WarWeaver/warweaver-${APP_ENV:-dev}/database/port }}/{{ op://WarWeaver/warweaver-${APP_ENV:-dev}/database/db_name }}"

# Neo4J
NEO4J_USERNAME="op://WarWeaver/warweaver-${APP_ENV:-dev}/neo4j/username"
NEO4J_PASSWORD="op://WarWeaver/warweaver-${APP_ENV:-dev}/neo4j/password"
NEO4J_URL="op://WarWeaver/warweaver-${APP_ENV:-dev}/neo4j/url"
