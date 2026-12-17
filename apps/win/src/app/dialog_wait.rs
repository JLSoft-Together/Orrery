use gpui::BackgroundExecutor;
use std::future::Future;
use std::time::Duration;

#[derive(Debug, PartialEq, Eq)]
pub enum Waited<T> {
    Done(T),
    Expired,
}

pub async fn within<T, F>(answer: F, wait: Duration, exec: &BackgroundExecutor) -> Waited<T>
where
    T: Send + 'static,
    F: Future<Output = T> + Send + 'static,
{
    let (tx, rx) = async_channel::bounded(2);
    let (late, timer) = (tx.clone(), exec.timer(wait));
    let answering = exec.spawn(async move {
        let got = answer.await;
        let _ = late.send(Waited::Done(got)).await;
    });
    let ticking = exec.spawn(async move {
        timer.await;
        let _ = tx.send(Waited::Expired).await;
    });
    let first = rx.recv().await.unwrap_or(Waited::Expired);
    drop((answering, ticking));
    first
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    async fn an_answer_in_time_wins_and_a_late_one_is_dropped(cx: &mut gpui::TestAppContext) {
        let exec = cx.executor();
        let (tx, rx) = async_channel::bounded::<u8>(1);
        tx.send(7).await.expect("send");
        let got = within(async move { rx.recv().await.unwrap_or(0) }, Duration::from_secs(5), &exec).await;
        assert_eq!(got, Waited::Done(7));
    }

    #[gpui::test]
    async fn the_deadline_drops_the_pending_dialog_answer(cx: &mut gpui::TestAppContext) {
        let exec = cx.executor();
        let (tx, rx) = async_channel::bounded::<u8>(1);
        let waiting = exec.spawn({
            let exec = exec.clone();
            async move { within(async move { rx.recv().await.unwrap_or(0) }, Duration::from_secs(300), &exec).await }
        });
        exec.run_until_parked();
        assert!(!tx.is_closed());
        exec.advance_clock(Duration::from_secs(301));
        assert_eq!(waiting.await, Waited::Expired);
        exec.run_until_parked();
        assert!(tx.is_closed());
    }
}
