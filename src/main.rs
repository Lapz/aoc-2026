use crate::solution::Solution;

mod day1;
mod day1_2025;
mod day2;
mod solution;

fn main() {
    // let _ = day1::Day1::run();
    assert_eq!(
        day2::Day2 {
            input_path: "data/day2.test.txt",
            instructions: "obbvb",
        }
        .run(),
        Ok(16)
    );

    assert_eq!(
        day2::Day2 {
            input_path: "data/day2.test.txt",
            instructions: "roygbv",
        }
        .run(),
        Ok(11)
    );

    assert_eq!(
        day2::Day2 {
            input_path: "data/day2.test.txt",
            instructions: "vbgyor",
        }
        .run(),
        Ok(30)
    );

    assert_eq!(
        day2::Day2 {
            input_path: "data/day2.test.txt",
            instructions: "vvvvvv",
        }
        .run(),
        Ok(35)
    );

    assert_eq!(
        day2::Day2 {
            input_path: "data/day2.txt",
            instructions: "yyyyrooroogoyorgvgggvryrrrgoggrrgrrgvrgryrgyryvgyoyyvvooggoryyvvgggvyyyyyrgvroyorrrggrrryrggrygrrorgrggrgrvgrvyvogyrrvvoyrorgyrryrooroogyvrvogvrvryvyvroroorggoyoyoygrvyvrvgyggoggrgyoggyooyryvvygyovorrryvyygyvggrggrrgyggvvrrrgrgyyrogyvovgrrrrggrggoyyrgryrrgrrryyygvrgvvovovyyovrgyoyrrvrgrvrrrrrrorgyrvvrggryrryvgvrgyrvgrvoyovyvgrorrygrrvrovgyrvorovvggyrgovyryvryyyyrrgovrygovvgorvgoryrrygooygvgyrgyvgryyovrryyrvooogrrgygogyrvyvrrgrvrgvrrgrgryyyyroyrvvvorggovyyyrorrvgygggrvryyyoyrggrrrvrgvroyggrrgvororyryooroygyroovyyrvyvyyrrgvvggoyrooyogoyyoyrryrorrrgrgvgvgyogvgorvrvyrgooyyoyyrgyyygrvryrrvgvrrggyvrrvrvgoyyyvgoyvoyryyovrryyyovvvygoggvoygyoovoyoyyovrgrrvrgggrygggvyvvygvgrgvgroygyoyyrrorrroroyoygvvgrrgoyyryvvgyvrovgrogyvryrovovvyorgygvyrvvgryygyygoygryroryyrgovyvvvgroggrygyryyyyygygyyvyorgryyrvggrorgyvoggyrgrrrggyovgvvgyyyyogyroygygvryyrygyrovrryooovygvgryrgrroyyrggvggrgrgvgryroyvgoyvrgyroyygyggrryygrorygrgyorvgoogyyvgggrvrrrrrvvygvryyrryggryogyyrygygyvoyvvvvoggoggryryyrvyrygrorrryyrrrogggyyogyrgvyyryyvryryrryyvgrgvvovorrrgyrgygrvygryyrorvgoryrovyrgryrooorrygvgyggr",
        }
        .run(),
        Ok(3930)
    )
}
