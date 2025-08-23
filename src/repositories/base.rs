#![allow(unused)]

use async_trait::async_trait;
use axum::{extract::Multipart, http::StatusCode};
use sqlx::{Error as SqlxError, PgPool};

#[async_trait]
pub trait Insertable {
    type Id: Send + Sync;
    type NewModel: Send + Sync;
    async fn insert(&self, pool: &PgPool, new: &Self::NewModel) -> Result<Self::Id, SqlxError>;
}

#[async_trait]
pub trait Updatable {
    type Id: Send + Sync;
    type UpdateModel: Send + Sync;
    async fn update(
        &self,
        pool: &PgPool,
        input_idx: Self::Id,
        data: &Self::UpdateModel,
    ) -> Result<u64, SqlxError>;
}

#[async_trait]
pub trait Deletable {
    type Id: Send + Sync;
    async fn delete(&self, pool: &PgPool, input_idx: Self::Id) -> Result<u64, SqlxError>;
}

#[async_trait]
pub trait SelectAll {
    type Model: Send + Sync;
    async fn select_all(&self, pool: &PgPool) -> Result<Vec<Self::Model>, SqlxError>;
}

#[async_trait]
pub trait FromMultipart {
    async fn from_multipart(payload: Multipart) -> Result<Self, StatusCode>
    where
        Self: Sized;
}

#[macro_export]
macro_rules! impl_crud_for {
    (
      repo: $Repo:ident,
      table: $table:literal,
      pk: $pk:ident : $Id:ty,
      model: $Model:ty { $( $col:ident ),* $(,)? }
    ) => {
        #[async_trait::async_trait]
        impl super::Insertable for $Repo {
            type Id = $Id;
            type NewModel = $Model; // 同一型別

            async fn insert(
                &self,
                pool: &sqlx::PgPool,
                new: &Self::NewModel
            ) -> Result<Self::Id, sqlx::Error>
            {
                use sqlx::{QueryBuilder, Postgres};

                // INSERT INTO table (pk, cols...) VALUES ($..)
                let mut qb = QueryBuilder::<Postgres>::new("INSERT INTO ");
                qb.push($table).push(" (")
                  .push(stringify!($pk));
                $(
                    qb.push(", ").push(stringify!($col));
                )*
                qb.push(") VALUES (")
                  .push_bind(&new.$pk);
                $(
                    qb.push(", ").push_bind(&new.$col);
                )*
                qb.push(") RETURNING ").push(stringify!($pk));

                let (id,): ($Id,) = qb.build_query_as().fetch_one(pool).await?;
                Ok(id)
            }
        }

        #[async_trait::async_trait]
        impl super::Updatable for $Repo {
            type Id = $Id;
            type UpdateModel = $Model; // 同一型別

            async fn update(
                &self,
                pool: &sqlx::PgPool,
                input_idx: Self::Id,
                data: &Self::UpdateModel
            ) -> Result<u64, sqlx::Error>
            {
                use sqlx::{QueryBuilder, Postgres};
                let mut qb = QueryBuilder::<Postgres>::new("UPDATE ");
                qb.push($table).push(" SET ");

                // 只更新非主鍵欄位
                let mut sep = qb.separated(", ");
                $(
                    sep.push(stringify!($col)).push(" = ").push_bind(&data.$col);
                )*
                qb.push(" WHERE ").push(stringify!($pk)).push(" = ").push_bind(input_idx);

                let res = qb.build().execute(pool).await?;
                Ok(res.rows_affected())
            }
        }

        #[async_trait::async_trait]
        impl super::Deletable for $Repo {
            type Id = $Id;

            async fn delete(
                &self,
                pool: &sqlx::PgPool,
                input_idx: Self::Id
            ) -> Result<u64, sqlx::Error>
            {
                use sqlx::{QueryBuilder, Postgres};
                let mut qb = QueryBuilder::<Postgres>::new("DELETE FROM ");
                qb.push($table)
                  .push(" WHERE ").push(stringify!($pk)).push(" = ").push_bind(input_idx);

                let res = qb.build().execute(pool).await?;
                Ok(res.rows_affected())
            }
        }

        #[async_trait::async_trait]
        impl super::SelectAll for $Repo {
            type Model = $Model;

            async fn select_all(
                &self,
                pool: &sqlx::PgPool
            ) -> Result<Vec<Self::Model>, sqlx::Error>
            {
                // 用 SELECT * + FromRow
                let sql = concat!("SELECT * FROM ", $table, " ORDER BY ", stringify!($pk));
                let rows = sqlx::query_as::<_, $Model>(sql).fetch_all(pool).await?;
                Ok(rows)
            }
        }
    };
}
