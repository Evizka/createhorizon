//! Example app: builds the README's first network and prints its summary.
//!
//! It imports two shared packages: `create-kinetics` for the solver and
//! `create-math` for the fixed-point values. The numbers it prints are the
//! ones the README documents for "Сеть 1".

use create_kinetics::{Axis, BlockPos, GearSize, Gearwheel, KineticPart, Kinetics, NetworkSummary};
use create_math::Fx;

const CRANK_SPEED_RPM: i32 = 16;
const CRANK_CAPACITY: i32 = 16;
const MILLSTONE_STRESS: i32 = 12;

/// The five parts of the README's first network, relative to the crank.
pub fn sample_network() -> Kinetics {
    Kinetics::from_parts(vec![
        KineticPart::HandCrank {
            position: BlockPos::new(0, 0, 0),
            axis: Axis::Z,
            speed: Fx::from_i32(CRANK_SPEED_RPM),
            capacity: Fx::from_i32(CRANK_CAPACITY),
        },
        KineticPart::Shaft {
            position: BlockPos::new(0, 0, 1),
            axis: Axis::Z,
        },
        KineticPart::Cogwheel(Gearwheel::new(
            BlockPos::new(0, 0, 2),
            Axis::Z,
            GearSize::Large,
        )),
        KineticPart::Cogwheel(Gearwheel::new(
            BlockPos::new(1, 1, 2),
            Axis::Z,
            GearSize::Small,
        )),
        KineticPart::Load {
            position: BlockPos::new(0, 0, -1),
            axis: Axis::Z,
            impact: Fx::from_i32(MILLSTONE_STRESS),
        },
    ])
}

/// Whole rpm of a fixed-point speed, rounded toward zero.
fn whole(value: Fx) -> i64 {
    value.raw() / Fx::SCALE
}

fn report(summary: &NetworkSummary) -> String {
    format!(
        "parts={} links={} networks={} driven={} max={} rpm overload={}",
        summary.part_count,
        summary.link_count,
        summary.network_count,
        summary.driven_parts,
        whole(summary.max_speed),
        summary.overstressed_networks,
    )
}

fn main() {
    let mut kinetics = sample_network();
    let summary = kinetics.solve();
    println!("{}", report(&summary));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_network_matches_the_readme() {
        let mut kinetics = sample_network();
        let summary = kinetics.solve();
        assert_eq!(summary.part_count, 5);
        assert_eq!(summary.link_count, 4);
        assert_eq!(summary.network_count, 1);
        assert_eq!(summary.driven_parts, 5);
        assert_eq!(summary.max_speed, Fx::from_i32(32));
        assert_eq!(summary.overstressed_networks, 0);
        assert_eq!(
            report(&summary),
            "parts=5 links=4 networks=1 driven=5 max=32 rpm overload=0"
        );
    }
}
