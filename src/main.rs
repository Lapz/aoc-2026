use crate::solution::Solution;

mod day1;
mod day1_2025;
mod day2;
mod day3;
mod solution;

fn main() {
    // let _ = day1::Day1::run();

    assert_eq!(
        day3::Day3 {
            input_path: "data/day3.test.txt",
        }
        .run(),
        Ok(1)
    );

    assert_eq!(
        day3::Day3 {
            input_path: "data/day3-2sq.test.txt",
        }
        .run(),
        Ok(2)
    );

    assert_eq!(
        day3::Day3 {
            input_path: "data/day3-5sq.test.txt",
        }
        .run(),
        Ok(5)
    );

    assert_eq!(
        day3::Day3 {
            input_path: "data/day3-30sq.test.txt",
        }
        .run(),
        Ok(30)
    );
}

//   assert_eq!(
//         day2::Day2 {
// input_path: "data/day2.test.txt",
// instructions: "obbvb".into(),
//         }
//         .run(),
//         Ok(16)
//     );

//     assert_eq!(
//         day2::Day2 {
//             input_path: "data/day2.test.txt",
//             instructions: "roygbv".into(),
//         }
//         .run(),
//         Ok(11)
//     );

//     assert_eq!(
//         day2::Day2 {
//             input_path: "data/day2.test.txt",
//             instructions: "vbgyor".into(),
//         }
//         .run(),
//         Ok(30)
//     );

//     assert_eq!(
//         day2::Day2 {
//             input_path: "data/day2.test.txt",
//             instructions: "vvvvvv".into(),
//         }
//         .run(),
//         Ok(35)
//     );

//     assert_eq!(
//         day2::Day2 {
//             input_path: "data/day2.txt",
//             instructions: "yyyyrooroogoyorgvgggvryrrrgoggrrgrrgvrgryrgyryvgyoyyvvooggoryyvvgggvyyyyyrgvroyorrrggrrryrggrygrrorgrggrgrvgrvyvogyrrvvoyrorgyrryrooroogyvrvogvrvryvyvroroorggoyoyoygrvyvrvgyggoggrgyoggyooyryvvygyovorrryvyygyvggrggrrgyggvvrrrgrgyyrogyvovgrrrrggrggoyyrgryrrgrrryyygvrgvvovovyyovrgyoyrrvrgrvrrrrrrorgyrvvrggryrryvgvrgyrvgrvoyovyvgrorrygrrvrovgyrvorovvggyrgovyryvryyyyrrgovrygovvgorvgoryrrygooygvgyrgyvgryyovrryyrvooogrrgygogyrvyvrrgrvrgvrrgrgryyyyroyrvvvorggovyyyrorrvgygggrvryyyoyrggrrrvrgvroyggrrgvororyryooroygyroovyyrvyvyyrrgvvggoyrooyogoyyoyrryrorrrgrgvgvgyogvgorvrvyrgooyyoyyrgyyygrvryrrvgvrrggyvrrvrvgoyyyvgoyvoyryyovrryyyovvvygoggvoygyoovoyoyyovrgrrvrgggrygggvyvvygvgrgvgroygyoyyrrorrroroyoygvvgrrgoyyryvvgyvrovgrogyvryrovovvyorgygvyrvvgryygyygoygryroryyrgovyvvvgroggrygyryyyyygygyyvyorgryyrvggrorgyvoggyrgrrrggyovgvvgyyyyogyroygygvryyrygyrovrryooovygvgryrgrroyyrggvggrgrgvgryroyvgoyvrgyroyygyggrryygrorygrgyorvgoogyyvgggrvrrrrrvvygvryyrryggryogyyrygygyvoyvvvvoggoggryryyrvyrygrorrryyrrrogggyyogyrgvyyryyvryryrryyvgrgvvovorrrgyrgygrvygryyrorvgoryrovyrgryrooorrygvgyggr".into(),
//         }
//         .run(),
//         Ok(3930)
//     );

//     assert_eq!(
//        {
//         let mut day2 =  day2::Day2 {
//             input_path: "data/day2.txt",
//             instructions: "yyyyrooroogoyorgvgggvryrrrgoggrrgrrgvrgryrgyryvgyoyyvvooggoryyvvgggvyyyyyrgvroyorrrggrrryrggrygrrorgrggrgrvgrvyvogyrrvvoyrorgyrryrooroogyvrvogvrvryvyvroroorggoyoyoygrvyvrvgyggoggrgyoggyooyryvvygyovorrryvyygyvggrggrrgyggvvrrrgrgyyrogyvovgrrrrggrggoyyrgryrrgrrryyygvrgvvovovyyovrgyoyrrvrgrvrrrrrrorgyrvvrggryrryvgvrgyrvgrvoyovyvgrorrygrrvrovgyrvorovvggyrgovyryvryyyyrrgovrygovvgorvgoryrrygooygvgyrgyvgryyovrryyrvooogrrgygogyrvyvrrgrvrgvrrgrgryyyyroyrvvvorggovyyyrorrvgygggrvryyyoyrggrrrvrgvroyggrrgvororyryooroygyroovyyrvyvyyrrgvvggoyrooyogoyyoyrryrorrrgrgvgvgyogvgorvrvyrgooyyoyyrgyyygrvryrrvgvrrggyvrrvrvgoyyyvgoyvoyryyovrryyyovvvygoggvoygyoovoyoyyovrgrrvrgggrygggvyvvygvgrgvgroygyoyyrrorrroroyoygvvgrrgoyyryvvgyvrovgrogyvryrovovvyorgygvyrvvgryygyygoygryroryyrgovyvvvgroggrygyryyyyygygyyvyorgryyrvggrorgyvoggyrgrrrggyovgvvgyyyyogyroygygvryyrygyrovrryooovygvgryrgrroyyrggvggrgrgvgryroyvgoyvrgyroyygyggrryygrorygrgyorvgoogyyvgggrvrrrrrvvygvryyrryggryogyyrygygyvoyvvvvoggoggryryyrvyrygrorrryyrrrogggyyogyrgvyyryyvryryrryyvgrgvvovorrrgyrgygrvygryyrorvgoryrovyrgryrooorrygvgyggr".into(),
//         };

//         day2
//         .rearrange();
//     day2
//        }.run(),
//         Ok(1)
//     )
