use time::{
    macros::{datetime, format_description},
    OffsetDateTime,
};

#[test]
fn test_time() {
    let now = OffsetDateTime::now_local().unwrap();

    println!("{:?}", now);

    let formatter = format_description!(
        version = 3,
        "[year base:calendar][month][day][hour][minute][second]"
    );
    let formatted = now.format(&formatter).unwrap();

    println!("{}", formatted);

    let formatted = datetime!(1924-07-01 20:00:01 UTC)
        .format(&formatter)
        .unwrap();

    println!("{}", formatted);
}
