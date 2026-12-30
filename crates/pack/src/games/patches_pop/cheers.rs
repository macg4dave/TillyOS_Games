//! What Ruby shouts in Patches Pop. Add, change or remove lines here.

use super::sim::Skill;

/// From this many points, the score is worth more of a cheer than the skill.
pub const HUGE_SCORE: u32 = 800;

/// The lines that suit a shot: by its score, or by its skill if it had one and
/// the score was not huge. The steps match the sizes of the score popups.
pub fn for_shot(points: u32, skill: Option<Skill>) -> &'static [&'static str] {
    match (points, skill) {
        (1600.., _) => EPIC,
        (HUGE_SCORE.., _) => HUGE,
        (_, Some(Skill::TrickBank)) => TRICK_BANK,
        (_, Some(Skill::Bank)) => BANK,
        (_, Some(Skill::TightGap)) => TIGHT_GAP,
        (_, Some(Skill::Avalanche)) => AVALANCHE,
        (_, Some(Skill::Rescue)) => RESCUE,
        (400.., None) => GREAT,
        (200.., None) => NICE,
        (_, None) => SMALL,
    }
}

const SMALL: &[&str] = &[
    "Not bad!",
    "Boop!",
    "Soft paws!",
    "Steady on!",
    "Tidy shot!",
    "Easy peasy!",
    "Little pop.",
    "Cute shot.",
    "Gentle tap.",
    "Warming up.",
    "Good start.",
    "One by one.",
    "Ooh, neat.",
    "Pat pat.",
    "Calm and steady.",
    "Keep going!",
    "Tiny pop!",
    "Nice and easy.",
    "That's a start.",
    "Little nibble.",
];

const NICE: &[&str] = &[
    "Nice, Patches!",
    "Good paw!",
    "Smooth!",
    "Clean pop!",
    "Bell-issimo!",
    "Ooh, cheeky!",
    "Right on!",
    "Snappy!",
    "Sweet aim!",
    "Pop goes wool!",
    "Cracking!",
    "Spot on!",
    "Nailed it!",
    "Too smooth!",
    "Lovely stuff!",
    "First try!",
    "Ding ding!",
    "Top-notch!",
    "Bosh!",
    "Proper job!",
    "Slick!",
    "Paw-some!",
    "Sharp eyes!",
    "Boom!",
    "Feline fine!",
    "Style points!",
];

const GREAT: &[&str] = &[
    "Purrfect, Patches!",
    "Super effective!",
    "Critical hit!",
    "Combo time!",
    "Cat-tastic!",
    "Hat trick!",
    "Big brain!",
    "No scope!",
    "Meow-velous!",
    "Look at that!",
    "Claw-some!",
    "High score!",
    "Wombo combo!",
    "S-rank shot!",
    "On fire!",
    "Pure skill!",
    "Mega pop!",
    "Whisker-sharp!",
    "Top bin!",
    "Brilliant!",
    "Pro gamer!",
    "1-UP!",
    "Level up!",
    "Chef's kiss!",
    "Gold bell luck!",
    "Clutch shot!",
    "Strike!",
    "Bullseye!",
];

const HUGE: &[&str] = &[
    "Go Patches!",
    "KO!",
    "MVP!",
    "Ultra combo!",
    "Wool-d class!",
    "Monster pop!",
    "New PB!",
    "Grand slam!",
    "Show-off!",
    "Paws of fury!",
    "Maximum purr!",
    "Boss move!",
    "Touchdown!",
    "Certified pro!",
    "What a chain!",
    "Huge drop!",
    "Massive pop!",
    "Sensational!",
];

const EPIC: &[&str] = &[
    "Unstoppable!",
    "Legend!",
    "Mind blown!",
    "Godlike!",
    "Jaw dropped!",
    "Absolute unit!",
    "Built different!",
    "Giga-cat!",
    "Hall of fame!",
    "No way!",
    "Unreal!",
    "Are you seeing this?!",
    "Total wipeout!",
    "Purr-fect storm!",
    "Legendary chain!",
    "Patches the GOAT!",
    "Off the charts!",
    "World record?!",
];

const TRICK_BANK: &[&str] = &[
    "Triple bank!",
    "Pinball wizard!",
    "Ricochet!",
    "Trick shot!",
    "Angle master!",
    "Geometry!",
    "Off the walls!",
    "Billiard pro!",
    "What a bounce!",
    "3-wall bank!",
];

const BANK: &[&str] = &[
    "Double bank!",
    "Off the wall!",
    "Sneaky angle!",
    "Banked it!",
    "Clean ricochet!",
    "Calculated!",
    "Sharp angle!",
    "Snooker shot!",
];

const TIGHT_GAP: &[&str] = &[
    "Thread the needle!",
    "Tight squeeze!",
    "Right through!",
    "How'd that fit?!",
    "Needle eye!",
    "Squeezed in!",
    "Laser aim!",
    "Pixel perfect!",
    "Through the gap!",
    "Precision!",
];

const AVALANCHE: &[&str] = &[
    "Avalanche!",
    "Timber!",
    "Dropped the lot!",
    "Rain of wool!",
    "Anchor snapped!",
    "Gravity wins!",
    "Down they go!",
    "Chain reaction!",
    "Clean cut!",
    "Wool waterfall!",
];

/// For wool brought back from the line.
const RESCUE: &[&str] = &[
    "Phew!",
    "Too close!",
    "What a save!",
    "Nine lives!",
    "Just in time!",
    "My heart!",
    "Safe again!",
    "Never in doubt!",
];

/// For a firefly caught.
pub const FIREFLY: &[&str] = &[
    "Got the firefly!",
    "Glow for it!",
    "So shiny!",
    "Lights out!",
    "Good catch!",
    "Bright idea!",
];

/// For enough wool for a rainbow ball.
pub const RAINBOW: &[&str] = &[
    "Rainbow wool!",
    "Every colour!",
    "Ooh, a rainbow!",
    "Pops anything!",
];

/// For a board cleared in half of par or less.
pub const FEW_SHOTS: &[&str] = &[
    "Big brain!",
    "Puzzle solved!",
    "So few shots!",
    "Way under par!",
    "Genius, Patches!",
    "Mastermind!",
    "All planned out!",
    "Clever paws!",
    "Not one wasted!",
    "Cracked it!",
];

/// For an empty board.
pub const CLEAR: &[&str] = &[
    "Clever Patches!",
    "GG!",
    "Flawless!",
    "Clean sweep!",
    "Checkmate!",
    "Stage clear!",
    "Victory!",
    "Mission passed!",
    "Speedrun!",
    "Board wiped!",
    "Catnap earned!",
    "GG EZ!",
    "You win that!",
    "All clear!",
    "Trophy time!",
    "Purrfect clear!",
    "Next board!",
    "Champion!",
    "Sweet victory!",
    "100% cleared!",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn better_scores_get_bigger_cheers_and_only_huge_ones_hide_a_skill() {
        let by_score = [30, 200, 400, 800, 1600].map(|points| for_shot(points, None));
        assert_eq!(by_score, [SMALL, NICE, GREAT, HUGE, EPIC]);
        let bank = [130, 799, 800, 1600].map(|points| for_shot(points, Some(Skill::Bank)));
        assert_eq!(bank, [BANK, BANK, HUGE, EPIC]);
    }
}
