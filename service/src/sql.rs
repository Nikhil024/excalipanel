//! What the server says to its database: a file by SQLite, or Postgres if that's set. It has the shape of the part of `rusqlite` that's used here, and
//! its errors, so that whoever asks needn't know which of the two there is. All SQL is written once, as SQLite takes it, and in a way that
//! [`words`] can turn into what Postgres takes. `docs/architecture/postgres.md` says what that asks of a new statement.

mod postgres;
mod words;

pub use postgres::{Address, How, is_away};
pub use crate::params;
pub use rusqlite::OptionalExtension;
pub(crate) use words::schema;

use postgres::Postgres;
use rusqlite::types::{FromSql, FromSqlError, Value, ValueRef};
use rusqlite::{Error, Result};
use std::ops::Deref;

/// One connection. Everybody else has to wait for it, as it's in the lock of the store.
pub enum Connection {
    File(rusqlite::Connection),
    Postgres(Box<Postgres>),
}

impl Connection {
    /// One to Postgres, with the locks that go with what it's for.
    pub fn to(address: &Address, how: How) -> crate::Result<Connection> {
        Ok(Connection::Postgres(Postgres::open(address, how)?.into()))
    }

    /// The file itself, for what only SQLite has.
    pub fn file(&self) -> crate::Result<&rusqlite::Connection> {
        match self {
            Connection::File(c) => Ok(c),
            Connection::Postgres(_) => Err(crate::Error::Broken("that's only done with a file, and the data is in Postgres".into())),
        }
    }

    pub fn file_mut(&mut self) -> crate::Result<&mut rusqlite::Connection> {
        match self {
            Connection::File(c) => Ok(c),
            Connection::Postgres(_) => Err(crate::Error::Broken("that's only done with a file, and the data is in Postgres".into())),
        }
    }

    pub(crate) fn postgres(&self) -> crate::Result<&Postgres> {
        match self {
            Connection::Postgres(p) => Ok(p),
            Connection::File(_) => Err(crate::Error::Broken("that's only done in Postgres, and the data is in a file".into())),
        }
    }

    pub fn execute(&self, sql: &str, p: impl Params) -> Result<usize> {
        match self {
            Connection::File(c) => c.execute(sql, rusqlite::params_from_iter(p.each())),
            Connection::Postgres(c) => c.execute(sql, &values(&p)?),
        }
    }

    /// Several statements without anything put into them, as SQLite takes them.
    pub fn execute_batch(&self, sql: &str) -> Result<()> {
        match self {
            Connection::File(c) => c.execute_batch(sql),
            Connection::Postgres(c) => c.batch(sql),
        }
    }

    pub fn query_row<T>(&self, sql: &str, p: impl Params, f: impl FnOnce(&Row) -> Result<T>) -> Result<T> {
        match self {
            Connection::File(c) => c.query_row(sql, rusqlite::params_from_iter(p.each()), |r| f(&Row::File(r))),
            Connection::Postgres(c) => c.query(sql, &values(&p)?)?.first().map_or(Err(Error::QueryReturnedNoRows), |r| f(&Row::Postgres(r))),
        }
    }

    pub fn prepare_cached(&self, sql: &str) -> Result<Statement<'_>> {
        Ok(match self {
            Connection::File(c) => Statement::File(c.prepare_cached(sql)?),
            Connection::Postgres(c) => Statement::Postgres(c, sql.into()),
        })
    }

    pub fn prepare(&self, sql: &str) -> Result<Statement<'_>> {
        self.prepare_cached(sql)
    }

    /// Begins to do several things together, with nobody else writing until that's over. What's read in it is what's there last.
    pub fn transaction(&mut self) -> Result<Transaction<'_>> {
        match self {
            Connection::File(c) => c.execute_batch("BEGIN IMMEDIATE")?,
            Connection::Postgres(c) => c.begin()?,
        }
        Ok(Transaction { db: self, open: true })
    }
}

/// Several things that are done together, or not at all if this goes away without `commit`.
pub struct Transaction<'c> {
    db: &'c Connection,
    open: bool,
}

impl Transaction<'_> {
    pub fn commit(mut self) -> Result<()> {
        match self.db {
            // it can be tried again if somebody else is in the way, and is taken back if it isn't
            Connection::File(c) => c.execute_batch("COMMIT")?,
            Connection::Postgres(c) => {
                self.open = false;
                c.commit()?;
            }
        }
        self.open = false;
        Ok(())
    }
}

impl Deref for Transaction<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.db
    }
}

impl Drop for Transaction<'_> {
    fn drop(&mut self) {
        match self.db {
            _ if !self.open => {}
            // SQLite may have taken it back by itself, such as with a full disk
            Connection::File(c) if c.is_autocommit() => {}
            Connection::File(c) => drop(c.execute_batch("ROLLBACK")),
            Connection::Postgres(c) => c.roll_back(),
        }
    }
}

pub enum Statement<'c> {
    File(rusqlite::CachedStatement<'c>),
    Postgres(&'c Postgres, String),
}

impl Statement<'_> {
    pub fn query(&mut self, p: impl Params) -> Result<Rows<'_>> {
        Ok(match self {
            Statement::File(s) => Rows::File(s.query(rusqlite::params_from_iter(p.each()))?),
            Statement::Postgres(c, sql) => Rows::Postgres(c.query(sql, &values(&p)?)?.into_iter(), vec![]),
        })
    }

    pub fn query_map<T, F: FnMut(&Row) -> Result<T>>(&mut self, p: impl Params, f: F) -> Result<Mapped<'_, F>> {
        Ok(Mapped { rows: self.query(p)?, f })
    }

    pub fn query_row<T>(&mut self, p: impl Params, f: impl FnOnce(&Row) -> Result<T>) -> Result<T> {
        self.query(p)?.next()?.map_or(Err(Error::QueryReturnedNoRows), |r| f(&r))
    }

    pub fn execute(&mut self, p: impl Params) -> Result<usize> {
        match self {
            Statement::File(s) => s.execute(rusqlite::params_from_iter(p.each())),
            Statement::Postgres(c, sql) => c.execute(sql, &values(&p)?),
        }
    }
}

pub enum Rows<'s> {
    File(rusqlite::Rows<'s>),
    /// All of them are here already, and the one that's looked at.
    Postgres(std::vec::IntoIter<Vec<Value>>, Vec<Value>),
}

impl Rows<'_> {
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Result<Option<Row<'_>>> {
        Ok(match self {
            Rows::File(r) => r.next()?.map(Row::File),
            Rows::Postgres(rest, now) => match rest.next() {
                None => None,
                Some(r) => {
                    *now = r;
                    Some(Row::Postgres(now))
                }
            },
        })
    }
}

pub struct Mapped<'s, F> {
    rows: Rows<'s>,
    f: F,
}

impl<T, F: FnMut(&Row) -> Result<T>> Iterator for Mapped<'_, F> {
    type Item = Result<T>;

    fn next(&mut self) -> Option<Result<T>> {
        match self.rows.next() {
            Ok(r) => r.map(|r| (self.f)(&r)),
            Err(e) => Some(Err(e)),
        }
    }
}

pub enum Row<'r> {
    File(&'r rusqlite::Row<'r>),
    Postgres(&'r [Value]),
}

impl Row<'_> {
    pub fn get_ref(&self, i: usize) -> Result<ValueRef<'_>> {
        match self {
            Row::File(r) => r.get_ref(i),
            Row::Postgres(r) => r.get(i).map(ValueRef::from).ok_or(Error::InvalidColumnIndex(i)),
        }
    }

    pub fn get<I: At, T: FromSql>(&self, i: I) -> Result<T> {
        let v = self.get_ref(i.at())?;
        // the same that rusqlite says
        T::column_result(v).map_err(|e| match e {
            FromSqlError::OutOfRange(n) => Error::IntegralValueOutOfRange(i.at(), n),
            FromSqlError::Other(e) => Error::FromSqlConversionFailure(i.at(), v.data_type(), e),
            _ => Error::InvalidColumnType(i.at(), i.at().to_string(), v.data_type()),
        })
    }
}

/// Which column. They only ever go by their number.
pub trait At: Copy {
    fn at(self) -> usize;
}

impl At for usize {
    fn at(self) -> usize {
        self
    }
}

/// Something that can be put into a statement: what it is to a database.
pub trait ToSql {
    fn value(&self) -> ValueRef<'_>;
}

impl<T: ToSql + ?Sized> ToSql for &T {
    fn value(&self) -> ValueRef<'_> {
        (**self).value()
    }
}

impl<T: ToSql> ToSql for Option<T> {
    fn value(&self) -> ValueRef<'_> {
        self.as_ref().map_or(ValueRef::Null, T::value)
    }
}

macro_rules! kinds {
    ($($t:ty: |$x:ident| $v:expr),* $(,)?) => { $(
        impl ToSql for $t {
            fn value(&self) -> ValueRef<'_> {
                let $x = self;
                $v
            }
        }
    )* };
}

kinds! {
    str: |s| ValueRef::Text(s.as_bytes()), String: |s| ValueRef::Text(s.as_bytes()), [u8]: |b| ValueRef::Blob(b), Vec<u8>: |b| ValueRef::Blob(b), bool: |b| ValueRef::Integer((*b).into()),
    f64: |n| ValueRef::Real(*n),
    i64: |n| ValueRef::Integer(*n), u8: |n| ValueRef::Integer((*n).into()), i32: |n| ValueRef::Integer((*n).into()), u32: |n| ValueRef::Integer((*n).into()), u16: |n| ValueRef::Integer((*n).into()), Value: |v| v.into(),
}

#[macro_export]
#[doc(hidden)]
macro_rules! params {
    ($($p:expr),* $(,)?) => { &[$(&$p as &dyn $crate::sql::ToSql),*] as &[&dyn $crate::sql::ToSql] };
}

/// What's put into a statement.
pub trait Params {
    fn each(&self) -> Vec<ValueRef<'_>>;
}

/// Nothing at all.
impl Params for [&(dyn ToSql + Send + Sync); 0] {
    fn each(&self) -> Vec<ValueRef<'_>> {
        vec![]
    }
}

impl Params for &[&dyn ToSql] {
    fn each(&self) -> Vec<ValueRef<'_>> {
        self.iter().map(|v| v.value()).collect()
    }
}

macro_rules! lists {
    ($($n:literal)*) => { $(
        impl<T: ToSql> Params for [T; $n] {
            fn each(&self) -> Vec<ValueRef<'_>> {
                self.iter().map(T::value).collect()
            }
        }
    )* };
}

lists!(1 2 3 4 5 6 7 8);

macro_rules! several {
    ($(($($t:ident $i:tt)*))*) => { $(
        impl<$($t: ToSql),*> Params for ($($t,)*) {
            fn each(&self) -> Vec<ValueRef<'_>> {
                vec![$(self.$i.value()),*]
            }
        }
    )* };
}

several!((A 0 B 1) (A 0 B 1 C 2) (A 0 B 1 C 2 D 3) (A 0 B 1 C 2 D 3 E 4) (A 0 B 1 C 2 D 3 E 4 F 5));

fn values(p: &impl Params) -> Result<Vec<Value>> {
    p.each().into_iter().map(|v| v.try_into().map_err(|e: FromSqlError| Error::ToSqlConversionFailure(e.into()))).collect()
}
