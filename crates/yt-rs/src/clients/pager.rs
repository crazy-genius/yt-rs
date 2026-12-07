//! Offset paging shared by every list endpoint that takes `$top`/`$skip`.

use crate::YouTrackClient;
use futures_util::Stream;
use serde::de::DeserializeOwned;
use std::collections::VecDeque;
use std::marker::PhantomData;

/// Walks a list endpoint page by page. Use [`Pager::next_page`] for batches or
/// [`Pager::into_stream`] for one item at a time.
///
/// YouTrack pages by offset, so items that move while you page (an issue
/// updated under `sort by: updated`) can show up twice or be skipped. Sort by
/// something stable, such as `sort by: created asc`, when that matters.
pub struct Pager<'a, T> {
    client: &'a YouTrackClient,
    path: String,
    query: Vec<(&'static str, String)>,
    page_size: i64,
    skip: i64,
    done: bool,
    _item: PhantomData<fn() -> T>,
}

impl<'a, T: DeserializeOwned> Pager<'a, T> {
    /// `$top`/`$skip` already in `query` are dropped: the pager owns them.
    /// A `page_size` below 1 is raised to 1.
    pub(crate) fn new(
        client: &'a YouTrackClient,
        path: impl Into<String>,
        mut query: Vec<(&'static str, String)>,
        page_size: i64,
    ) -> Self {
        query.retain(|(k, _)| *k != "$top" && *k != "$skip");
        Self {
            client,
            path: path.into(),
            query,
            page_size: page_size.max(1),
            skip: 0,
            done: false,
            _item: PhantomData,
        }
    }

    /// The next non-empty page, or `None` once a short or empty page was seen.
    /// After an error the same page is requested again on the next call.
    pub async fn next_page(&mut self) -> crate::Result<Option<Vec<T>>> {
        if self.done {
            return Ok(None);
        }
        let mut query = self.query.clone();
        query.push(("$top", self.page_size.to_string()));
        query.push(("$skip", self.skip.to_string()));

        let page: Vec<T> = self.client.get(&self.path, Some(&query)).await?;
        self.skip += page.len() as i64;
        self.done = (page.len() as i64) < self.page_size;
        Ok(if page.is_empty() { None } else { Some(page) })
    }

    /// Every item, one at a time; a page is fetched only when the previous one
    /// is used up. The stream ends after the first error. It is not `Unpin`:
    /// wrap it in `std::pin::pin!` before calling `TryStreamExt::try_next`.
    pub fn into_stream(self) -> impl Stream<Item = crate::Result<T>> + 'a
    where
        T: 'a,
    {
        futures_util::stream::try_unfold(
            (self, VecDeque::new()),
            |(mut pager, mut buf)| async move {
                if buf.is_empty() {
                    match pager.next_page().await? {
                        Some(page) => buf = VecDeque::from(page),
                        None => return Ok(None),
                    }
                }
                Ok(buf.pop_front().map(|item| (item, (pager, buf))))
            },
        )
    }
}
