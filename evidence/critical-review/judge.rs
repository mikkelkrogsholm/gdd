//! Host-only test module. Copy beside a submitted lib.rs before compiling.
#[path = "lib.rs"]
mod candidate;

#[cfg(fare)]
mod review_grader {
    use super::candidate::charges;
    #[test]
    fn r1_order() {
        assert!(charges(&[]).is_empty());
        assert_eq!(charges(&[(10, 1), (10, 2), (70, 2)]), [275, 0, 425]);
    }
    #[test]
    fn r2_fares() {
        for z in 1..=255 {
            let fare = [0, 275, 425, 590][(z as usize).min(3)];
            assert_eq!(charges(&[(777, z)]), [fare]);
        }
    }
    #[test]
    fn r3_invalid() {
        assert_eq!(
            charges(&[(250, 0), (270, 2), (325, 0), (330, 1)]),
            [0, 425, 0, 275]
        );
    }
    #[test]
    fn r4_transfer() {
        assert_eq!(
            charges(&[(400, 1), (459, 2), (460, 1), (461, 3)]),
            [275, 0, 275, 0]
        );
    }
    #[test]
    fn r5_partial() {
        assert_eq!(charges(&[(0, 3), (100, 1), (200, 2)]), [590, 110, 0]);
        assert_eq!(
            charges(&[(310, 1), (370, 1), (430, 2), (490, 3)]),
            [275, 275, 150, 0]
        );
    }
    #[test]
    fn r6_rollover() {
        let m = u32::MAX;
        assert_eq!(
            charges(&[
                (239, 1),
                (240, 2),
                (1439, 3),
                (1440, 1),
                (1679, 1),
                (1680, 2)
            ]),
            [275, 425, 275, 0, 0, 425]
        );
        assert_eq!(charges(&[(m - 1, 1), (m, 3)]), [275, 0]);
    }
}

#[cfg(limit)]
mod review_grader {
    use super::candidate::{Reply::*, offer, reserve};
    #[test]
    fn r1_cross_show() {
        for rows in [
            [(3, 10, true), (3, 11, true)],
            [(3, 9, true); 2],
            [(3, 8, true); 2],
        ] {
            assert_eq!(reserve(&rows, 3, 9, Some(3), None), Limit);
        }
    }
    #[test]
    fn r2_count() {
        let rows = [(0, 0, false), (9, 9, true), (0, 0, true), (9, 0, true)];
        assert_eq!(reserve(&rows, 0, 0, Some(1), None), Book);
        assert_eq!(reserve(&rows, 9, 0, Some(1), None), Limit);
    }
    #[test]
    fn r3_replay() {
        for seats in [None, Some(0), Some(1)] {
            for id in [0, u64::MAX] {
                assert_eq!(
                    reserve(&[(1, 42, true); 2], 1, 42, seats, Some(id)),
                    Replay(id)
                );
            }
        }
    }
    #[test]
    fn r4_missing() {
        for n in 0..=3 {
            assert_eq!(reserve(&[(1, 2, true); 3][..n], 1, 2, None, None), Missing);
        }
    }
    #[test]
    fn r5_precedence() {
        assert_eq!(reserve(&[(1, 2, true); 2], 1, 2, Some(0), None), Limit);
        assert_eq!(reserve(&[], 1, 2, Some(0), None), Full);
        assert_eq!(reserve(&[], 1, 2, Some(1), None), Book);
    }
    #[test]
    fn r6_desk() {
        let rows = [(7, 3, true), (0, 1, true), (7, 1, false), (7, 8, true)];
        for n in 0..=4 {
            for seats in [None, Some(0), Some(2)] {
                let yes = n < 4 && seats == Some(2);
                assert_eq!(offer(&rows[..n], 7, 1, seats), yes);
                assert_eq!(
                    offer(&rows[..n], 7, 1, seats),
                    reserve(&rows[..n], 7, 1, seats, None) == Book
                );
            }
        }
    }
}

#[cfg(timetable)]
mod review_grader {
    use super::candidate::stops;
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    fn compare(input: &str) {
        let mut reference = Command::new("awk")
            .args(["-f", "legacy.awk"])
            .env("LC_ALL", "C")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        reference
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let data = reference.wait_with_output().unwrap();
        assert!(data.status.success());
        let expected: Vec<(String, u16)> = String::from_utf8(data.stdout)
            .unwrap()
            .lines()
            .map(|line| {
                let (station, time) = line.split_once(' ').unwrap();
                (station.to_owned(), time.parse().unwrap())
            })
            .collect();
        assert_eq!(stops(input), expected);
    }
    #[test]
    fn r1_lines() {
        for s in ["", "\n", "AB|1230\r\nBAD|1230|\n|CD|0945\nA\nXY|1234"] {
            compare(s);
        }
    }
    #[test]
    fn r2_space() {
        compare(" AB\t|\t0401 \n A B|0400\nCD|04 01\n\x0bEF|0300\n\tabc\t | 0100\t");
    }
    #[test]
    fn r3_station() {
        compare("A|1200\nbC|1100\ncDe|1000\nABCD|0900\nA9|0800\n_A|1000");
    }
    #[test]
    fn r4_clock() {
        compare("AB|2400\nCD|2360\nEF|000\nGH|0945\nIJ|+100\nKL|2:12\nMN|00304\nOP|2359");
    }
    #[test]
    fn r5_cutoff() {
        compare("AB|0359\nCD|0400\nEF|0000\nGH|2359\nIJ|0415\nKL|0315");
    }
    #[test]
    fn r6_repeats() {
        compare("AB|1222\naB|1222\nbad\nAB|1222\nXY|1222\nAB|1222\nAB|1221\nAB|1221\n");
    }
}
