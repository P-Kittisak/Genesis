//! ไอคอนพิกเซลของพลังทั้ง 9 วาดเป็น SVG

use gw_world::Power;
use leptos::prelude::*;

fn rows(p: Power) -> [&'static str; 11] {
    match p {
        Power::Rain => [
            "...........",
            "....www....",
            "..wwwwww...",
            ".wwwwwwwww.",
            ".gggggggwg.",
            "...........",
            "..b...b..b.",
            "..b.b.b..b.",
            "....b...b..",
            ".b..b.b.b..",
            ".b....b....",
        ],
        Power::Bless => [
            ".....y.....",
            ".y...y...y.",
            "..y.....y..",
            "....yyy....",
            "...yWWWy...",
            "yy.yWWWy.yy",
            "...yWWWy...",
            "....yyy....",
            "..y.....y..",
            ".y...y...y.",
            ".....y.....",
        ],
        Power::Inspire => [
            "...yyyyy...",
            "..yWWWyyy..",
            ".yWWyyyyyy.",
            ".yWyyyyyyy.",
            ".yyyyoyyyy.",
            "..yyyoyyy..",
            "...yyoyy...",
            "....ggg....",
            "....GGG....",
            "....ggg....",
            ".....G.....",
        ],
        Power::Raise => [
            ".....W.....",
            "....WWW....",
            "...W.W.W...",
            ".....W.....",
            ".....l.....",
            "....lln....",
            "...lllnn...",
            "..llelnnn..",
            ".lleelnenn.",
            ".eeeeeeeee.",
            "eeeeeeeeeee",
        ],
        Power::Lower => [
            ".....W.....",
            ".....W.....",
            "...W.W.W...",
            "....WWW....",
            ".....W.....",
            "...........",
            "ee.......ee",
            "eeb..b..bee",
            "llbbbbbbbll",
            "nnBBBBBBBnn",
            "nnnBBBBBnnn",
        ],
        Power::Lightning => [
            "......yyy..",
            ".....yyy...",
            "....yyy....",
            "...yyy.....",
            "..yyyyyyy..",
            ".....yyy...",
            "....yyy....",
            "...yyy.....",
            "...yy......",
            "..yy.......",
            "..y........",
        ],
        Power::Plague => [
            "...wwwww...",
            "..wwwwwww..",
            ".wwwwwwwww.",
            ".wkkwwwkkw.",
            ".wkkwwwkkw.",
            ".wwwwkwwww.",
            "..wwwwwww..",
            "...wkwkw...",
            "...wkwkw...",
            "e..wwwww..e",
            ".e.......e.",
        ],
        Power::Quake => [
            "...........",
            "..ll...nn..",
            ".llll.nnnn.",
            ".lele.nene.",
            ".llll..nnn.",
            "eeeek.eeeee",
            "llllkk.lnnn",
            "nnnlk.lnnnn",
            "nnnnkk.nnnn",
            "NNNkk.NNNNN",
            "NNNNk.NNNNN",
        ],
        Power::Meteor => [
            ".........oo",
            ".......ooy.",
            "......oyyo.",
            "....ooyyo..",
            "...oyyWo...",
            "..nnnWyo...",
            ".nNnnno....",
            ".nnnNno....",
            ".nNnnn.....",
            "..nnn......",
            "...........",
        ],
    }
}

fn paint(c: char) -> Option<&'static str> {
    Some(match c {
        'W' => "#fffaf0",
        'w' => "#d9e1e6",
        'g' => "#a3adb8",
        'G' => "#737b88",
        'k' => "#231f1b",
        'b' => "#7fc0ea",
        'B' => "#3f7fc0",
        'y' => "#f2c84b",
        'o' => "#e98a35",
        'l' => "#cfa676",
        'n' => "#9a7050",
        'N' => "#6d4c39",
        'e' => "#86b44c",
        _ => return None,
    })
}

pub fn power_icon(p: Power) -> impl IntoView {
    let dots: Vec<_> = rows(p)
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row.chars().enumerate().filter_map(move |(x, c)| paint(c).map(|f| (x, y, f))))
        .map(|(x, y, fill)| view! { <rect x=x y=y width="1.02" height="1.02" fill=fill /> })
        .collect();
    view! { <svg viewBox="0 0 11 11" aria-hidden="true">{dots}</svg> }
}
