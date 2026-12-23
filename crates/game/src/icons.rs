//! ไอคอนพิกเซลของพลังทั้ง 40 วาดเป็น SVG

use gw_world::{Planet, Power};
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
        Power::Drought => [
            ".....y.....",
            "..y.yyy.y..",
            "...yyWyy...",
            ".yyyWWWyyy.",
            "...yyWyy...",
            "..y.yyy.y..",
            ".....y.....",
            "nnnnknnnnnn",
            "lllkkllkkll",
            "nkknnknnknn",
            "NNNNNkNNNNN",
        ],
        Power::Storm => [
            ".ggwwwwwgg.",
            "gwwwwwwwwwg",
            ".gGGGGGGGg.",
            "..wwwwwww..",
            "...gGGGGg..",
            "...wwwww...",
            "....gGGg...",
            "....www....",
            ".....gG....",
            "....ww.....",
            "..ll.g.ll..",
        ],
        Power::Tsunami => [
            "...........",
            "....www....",
            "..wwbbbw...",
            ".wbbBBbbw..",
            ".wbB...bbw.",
            "wbbB....w..",
            "wbB........",
            "bbBB.......",
            "bbbBBb..b..",
            "bbbbBBBbBBb",
            "BBBBBBBBBBB",
        ],
        Power::Chill => [
            ".....W.....",
            "..W..W..W..",
            "...W.W.W...",
            ".b..WWW..b.",
            "..b.WbW.b..",
            "WWWWWbWWWWW",
            "..b.WbW.b..",
            ".b..WWW..b.",
            "...W.W.W...",
            "..W..W..W..",
            ".....W.....",
        ],
        Power::Warmth => [
            "...........",
            "..o...o...o",
            ".o...o...o.",
            ".o...o...o.",
            "..y...y...y",
            "...y...y..y",
            "..y...y...y",
            ".y...y...y.",
            "...........",
            ".lleelleel.",
            "eeeeeeeeeee",
        ],
        Power::Eclipse => [
            "....yyy....",
            "..yyoooyy..",
            ".yoPPPPPoy.",
            ".yPPkkkPPy.",
            "yoPkkkkkPoy",
            "yoPkkkkkPoy",
            "yoPkkkkkPoy",
            ".yPPkkkPPy.",
            ".yoPPPPPoy.",
            "..yyoooyy..",
            "....yyy....",
        ],
        Power::Level => [
            "...........",
            ".W.......W.",
            ".WW.....WW.",
            "WWWW...WWWW",
            ".WW.....WW.",
            ".W.......W.",
            "...........",
            "eeeeeeeeeee",
            "eleeeleeele",
            "lllllllllll",
            "nnnnnnnnnnn",
        ],
        Power::Forest => [
            "...d.......",
            "..ddd...d..",
            ".ddedd.ddd.",
            ".deeed.ded.",
            "ddeeeddeeed",
            ".deeedddeed",
            "ddeeedddeed",
            "...n...dn..",
            "...n....n..",
            ".eeeeeeeee.",
            "eeeeeeeeeee",
        ],
        Power::River => [
            "eeee.bb.eee",
            "eeee.bBbeee",
            "eeeebBbeeee",
            "eeebBb.eeee",
            "eebBb.eeeee",
            "eebBbbeeeee",
            "eeebBBbbeee",
            "eeee.bBBbee",
            "eeeeebBBbee",
            "eeebbBBbeee",
            "bbbBBBbbbbb",
        ],
        Power::Ore => [
            "...........",
            ".....W.....",
            "...bbWbb...",
            "..bbbWbbb..",
            ".bWWbWbbbB.",
            ".bbbbbbBBB.",
            "..bbbBBBB..",
            "...bbBBB...",
            "....bBB....",
            ".....B.....",
            "...........",
        ],
        Power::Volcano => [
            "....o.y....",
            "..o.yo..o..",
            "...oyyo....",
            "....yWo....",
            "...nooon...",
            "...noNon...",
            "..nnooNNn..",
            "..nnnoNNN..",
            ".nnnooNNNN.",
            ".nnnnoNNNN.",
            "eennnnNNNee",
        ],
        Power::Manna => [
            ".y..y..y...",
            "...y..y..y.",
            ".y..y...y..",
            "...........",
            "..yyyyyyy..",
            ".ylllllnly.",
            "llllnllllll",
            ".nnnnnnnnn.",
            "..nlnlnln..",
            "..nnnnnnn..",
            "...........",
        ],
        Power::Elixir => [
            "....ww.....",
            "...GGGG....",
            "....ww.....",
            "....ww.....",
            "...wmmw....",
            "..wmmmmw.W.",
            ".wmmWmmmw..",
            ".wmWmmmmw..",
            ".wmmmmmmw..",
            "..wmmmmw.W.",
            "...wwww....",
        ],
        Power::Ward => [
            ".yyyyyyyyy.",
            ".yWWWWbbby.",
            ".yWWWWbbby.",
            ".yWWyybbby.",
            ".yWyyyybby.",
            ".yWWyybbby.",
            ".yWWWWbbby.",
            "..yWWWbby..",
            "..yWWWbby..",
            "...yWby....",
            "....yy.....",
        ],
        Power::Tribe => [
            ".....W.....",
            "..W.....W..",
            "....sss....",
            "....sks....",
            "....sss....",
            "..s.nnn.s..",
            "..sssssss..",
            "....sss....",
            "....nnn....",
            "...ss.ss...",
            ".lllllllll.",
        ],
        Power::Guide => [
            ".....y.....",
            "....yyy....",
            ".yyyyWyyyy.",
            "..yyWWWyy..",
            "...yyWyy...",
            "..yyy.yyy..",
            "..y.....y..",
            "...........",
            ".w..w..w...",
            "...w..w..w.",
            "eeeeeeeeeee",
        ],
        Power::Prophet => [
            "...yyyyy...",
            "..y.....y..",
            "...yyyyy...",
            "....sss....",
            "....sks.y..",
            "....www.y..",
            "...wwwwwy..",
            "..swwwwsy..",
            "...wwwwwy..",
            "...wwwwwy..",
            "..wwwwwwwy.",
        ],
        Power::Appear => [
            "y..y...y..y",
            ".y..yyy..y.",
            "...yWWWy...",
            "...WWWWW...",
            "yy.WbWbW.yy",
            "...WWWWW...",
            "...yWWWy...",
            ".wwwwwwwww.",
            "wwWWWWWWWww",
            ".wwwwwwwww.",
            "...........",
        ],
        Power::Sage => [
            "...........",
            ".y...y...y.",
            ".yy.yyy.yy.",
            ".yyyyyyyyy.",
            ".yyyyyyyyy.",
            ".yryybyyry.",
            ".yyyyyyyyy.",
            ".ooooooooo.",
            "...........",
            "...........",
            "...........",
        ],
        Power::Soothe => [
            "...........",
            "....bbb....",
            "..bbbbbbb..",
            ".bbkbbbkbb.",
            ".bkbkbkbkb.",
            ".bbbbbbbbb.",
            ".bbkbbbkbb.",
            "..bbkkkbb..",
            "....bbb....",
            ".b.......b.",
            "..b.b.b.b..",
        ],
        Power::Embolden => [
            "w.........w",
            "ww.......ww",
            ".ww.....ww.",
            "..ww...ww..",
            "...ww.ww...",
            "....www....",
            "...ww.ww...",
            ".yww...wwy.",
            "..yy...yy..",
            ".nn.y.y.nn.",
            "rn.......nr",
        ],
        Power::Friendship => [
            "...........",
            "..hh...hh..",
            ".hhhh.hhhh.",
            ".hWhhhhhhh.",
            ".hhhhhhhhh.",
            ".hhhhhhhhh.",
            "..hhhhhhh..",
            "...hhhhh...",
            "....hhh....",
            ".....h.....",
            "...........",
        ],
        Power::Peace => [
            ".......ww..",
            "......wwww.",
            ".....wwwkwo",
            "w...wwwwww.",
            "wwwwwwwwww.",
            ".wwwwwwww..",
            "..wwwwww...",
            "...wwww....",
            "....ww..d..",
            "......ddd..",
            ".....d.d...",
        ],
        Power::Provoke => [
            "r.......r..",
            ".r.....r...",
            "..rr.rrr...",
            "..rrrrrrr..",
            ".rryrrryrr.",
            ".rrryryrrr.",
            ".rrrrrrrrr.",
            "..rkkkkkr..",
            "..rkwkwkr..",
            "...rrrrr...",
            "....rrr....",
        ],
        Power::Revolt => [
            "..o........",
            ".oyo.rrrrr.",
            ".oyo.rrrrrr",
            "..n..rrrrr.",
            "..n..rr....",
            "..n..r.....",
            ".sss.r..sss",
            ".sss.r..sss",
            "..s.....s..",
            ".nnn...nnn.",
            "nnnnn.nnnnn",
        ],
        Power::Locusts => [
            "...e.......",
            ".eedk..w...",
            "ddddde.....",
            ".d.d.d..e..",
            ".w...eedk..",
            "....ddddde.",
            "..e..d.d.d.",
            "eedk.......",
            "dddde..w...",
            "d.d.d...e..",
            ".....eeddk.",
        ],
        Power::Fire => [
            ".....r.....",
            "....rr...r.",
            "..r.rrr.rr.",
            ".rr.rorrrr.",
            ".rrrrooror.",
            ".rroroyoor.",
            "rroooyyoorr",
            "rrooyyyyoor",
            ".rooyWWyor.",
            "..royWWyr..",
            "...rooorr..",
        ],
        Power::Curse => [
            "...ppppp...",
            "..pPPPPPp..",
            ".pPkPPPkPp.",
            "pPPPkPkPPPp",
            "pPPPPkPPPPp",
            "pPPPkPkPPPp",
            ".pPkPPPkPp.",
            "..pPPPPPp..",
            "...ppppp...",
            "..p..p..p..",
            ".p...p...p.",
        ],
        Power::Darkness => [
            "...kkkk....",
            "..kPPPk....",
            ".kPPk....w.",
            "kPPk.......",
            "kPPk..w....",
            "kPPk.......",
            "kPPPk...k..",
            ".kPPPkkkPk.",
            "..kPPPPPk..",
            "...kkkkk...",
            ".w.......w.",
        ],
        Power::Dragon => [
            "..R....R...",
            ".RoR..RoR..",
            ".RooRRooR..",
            "..RoorRor..",
            "....rrrr.rr",
            "r..rrrrrrry",
            "rr.rrrrr.rr",
            ".rrrooorr..",
            "..rrooorr..",
            "...rr.rr...",
            "...r..r....",
        ],
        Power::Judgement => [
            ".....y.....",
            "....yyy....",
            ".yyyyWyyyy.",
            ".w...W...w.",
            ".w...y...w.",
            "www..y..www",
            "WWW..y..WWW",
            ".....y.....",
            "....yyy....",
            "..yyyyyyy..",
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
        'r' => "#e8644a",
        'R' => "#9c2f2f",
        'p' => "#b184e0",
        'P' => "#5d3f86",
        'd' => "#4f7f34",
        'm' => "#7fe0b8",
        's' => "#e8b88c",
        'h' => "#f08cb0",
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

/// ภาพพิกเซลขนาดเท่าไรก็ได้ ใช้ชุดสีเดียวกับไอคอนพลัง `c` คือสีที่ส่งเข้ามา
fn pixels(rows: Vec<String>, class: &'static str, color: String) -> impl IntoView {
    let (w, h) = (rows.first().map_or(0, |r| r.chars().count()), rows.len());
    let dots = rows.into_iter().enumerate().flat_map(|(y, row)| {
        // จุดสีเดียวกันที่ติดกันรวมเป็นแท่งเดียว
        let mut runs: Vec<(char, usize, usize)> = vec![];
        for (x, c) in row.chars().enumerate() {
            match runs.last_mut() {
                Some(r) if r.0 == c => r.2 += 1,
                _ => runs.push((c, x, 1)),
            }
        }
        runs.into_iter().map(move |(c, x, n)| (c, x, y, n)).collect::<Vec<_>>()
    });
    let dots = dots.filter_map(|(c, x, y, n)| {
        let fill = if c == 'c' { color.clone() } else { shade(c)?.to_string() };
        Some(view! { <rect x=x y=y width=n height="1.02" fill=fill /> })
    });
    view! {
        <svg class=class viewBox=format!("0 0 {w} {h}") aria-hidden="true" shape-rendering="crispEdges">
            {dots.collect::<Vec<_>>()}
        </svg>
    }
}

/// สีของภาพประกอบ ต่างจากสีไอคอนพลัง
fn shade(c: char) -> Option<&'static str> {
    Some(match c {
        // นกฮูก
        'b' => "#6b4a2e",
        'B' => "#8f6a42",
        't' => "#d9b98a",
        'w' => "#fff8e6",
        'k' => "#17140f",
        'o' => "#f2a93b",
        'q' => "#e9eef0",
        // ผิว ผม
        '1' => "#f3cfa6",
        '2' => "#dfa878",
        '3' => "#b87b4e",
        '4' => "#80502f",
        '5' => "#2a211b",
        '6' => "#5e3a22",
        '7' => "#c98b3a",
        '8' => "#b9b4a8",
        '9' => "#8c3b2a",
        'e' => "#1b1712",
        'm' => "#8e3f34",
        // ของใช้
        'g' => "#f2c84b",
        'G' => "#a97f22",
        'r' => "#e8644a",
        'R' => "#9c352a",
        's' => "#9aa7b0",
        'S' => "#5f6c76",
        'l' => "#8fbf5a",
        'L' => "#5c8a3a",
        'i' => "#bfe6f5",
        'I' => "#7fb6d8",
        'p' => "#f49ac1",
        'u' => "#2f6fa8",
        'U' => "#1d4b7a",
        'x' => "#3a1a16",
        'v' => "#ff8a3c",
        'V' => "#c9421f",
        'a' => "#ece7da",
        'A' => "#c9bf9f",
        _ => return None,
    })
}

fn art(rows: &[&str], class: &'static str) -> impl IntoView + use<> {
    pixels(rows.iter().map(|r| r.to_string()).collect(), class, String::new())
}

pub fn owl_icon() -> impl IntoView {
    art(
        &[
            "..b........b..",
            "..bb......bb..",
            "..bBBBBBBBBb..",
            ".bBwwwBBwwwBb.",
            ".bwwwwwwwwwwb.",
            ".bwkkwoowkkwb.",
            ".bwkkwoowkkwb.",
            ".bBwwwoowwwBb.",
            ".bBBttttttBBbq",
            ".bBttbttbttBqw",
            ".bBtbttbttbqwb",
            ".bBttbttbttqBb",
            "..bBttttttBBb.",
            "...oo.bb.oo...",
        ],
        "owl-face",
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Letter,
    Promise,
    Child,
    Snow,
    Flower,
    Heat,
    Wolves,
    Vine,
    Saucer,
    Star,
}

pub fn mark(m: Mark) -> impl IntoView {
    let rows: &[&str] = match m {
        Mark::Letter => &[
            "AAAAAAAAAAA",
            "AaaaaaaaaaA",
            "AAaaaaaaaAA",
            "AaAaaaaaAaA",
            "AaaAarraAaA",
            "AaaaArrAaaA",
            "AaaaaaaaaaA",
            "AAAAAAAAAAA",
        ],
        Mark::Promise => &[
            "...aaaaaaa.",
            "..aAAaAAAa.",
            "..aaaaaaaa.",
            "..aAAAaAaa.",
            "..aaaaaaaa.",
            "..aAAaarra.",
            "..aaaarrrr.",
            ".aaaaaarr..",
        ],
        Mark::Child => &[
            "....666....",
            "...61116...",
            "...1e1e1...",
            "...11m11...",
            "....111....",
            "..grrrrrg..",
            "....rrr....",
            "....6.6....",
        ],
        Mark::Snow => &[
            ".....i.....",
            ".i...i...i.",
            "..i..i..i..",
            "...iiiii...",
            "iiiiiiiiiii",
            "...iiiii...",
            "..i..i..i..",
            ".i...i...i.",
            ".....i.....",
        ],
        Mark::Flower => &[
            "....pp.....",
            "..ppppp....",
            "..ppggpp...",
            "..ppggpp...",
            "...pppp....",
            "....l..ll..",
            "..l.l.ll...",
            "...lll.....",
            "....l......",
        ],
        Mark::Heat => &[
            ".....v.....",
            "....vv..v..",
            "...vvv.vv..",
            "..vvgvvvv..",
            "..vggvgvv..",
            ".vvgggggvv.",
            ".vggaaggvv.",
            "..vggaggv..",
            "...vvvvv...",
        ],
        Mark::Wolves => &[
            ".S.......S.",
            ".SS.....SS.",
            ".SsS...SsS.",
            ".SssSSSssS.",
            ".SsgssssgS.",
            "..SssssssS.",
            "...SsssS...",
            "....SkS....",
        ],
        Mark::Vine => &[
            "....pp.....",
            "...p..p....",
            "...p.......",
            "...pp......",
            "....ppp....",
            "..p...pp...",
            "..pp.ppp...",
            ".bbppppbbb.",
        ],
        Mark::Saucer => &[
            "...........",
            "....iii....",
            "...iiiii...",
            "..sssssss..",
            ".sgsgsgsgs.",
            "..SSSSSSS..",
            "....l.l....",
            "...l...l...",
        ],
        Mark::Star => &[
            ".....g.....",
            "....ggg....",
            "....ggg....",
            "ggggggggggg",
            ".ggggggggg.",
            "..ggggggg..",
            "..ggg.ggg..",
            ".gg.....gg.",
        ],
    };
    art(rows, "mark")
}

/// หน้าคนในการ์ดและจดหมาย
pub fn portrait(looks: [f32; 4], color: String, age: u8) -> impl IntoView {
    let pick = |k: usize, n: usize| ((looks[k] * n as f32) as usize).min(n - 1);
    let skin = ['1', '2', '3', '4'][pick(0, 4)];
    let hair = ['5', '6', '7', '8', '9'][pick(1, 5)];
    let base: [&str; 13] = match pick(2, 5) {
        0 => [
            "............",
            "...hhhhhh...",
            "..hhhhhhhh..",
            "..hhssssshh.",
            "..hssssssh..",
            "..sesssses..",
            "..ssssssss..",
            "..sssmmsss..",
            "...ssssss...",
            "....ssss....",
            "..cccccccc..",
            ".cccccccccc.",
            ".cccccccccc.",
        ],
        1 => [
            "...hhhhhh...",
            "..hhhhhhhh..",
            ".hhhhhhhhhh.",
            ".hhssssshhh.",
            ".hhsssssshh.",
            ".hhesssseHh.",
            ".hhsssssshh.",
            ".hhssmmsshh.",
            ".hh.ssss.hh.",
            ".hh.ssss.hh.",
            "..cccccccc..",
            ".cccccccccc.",
            ".cccccccccc.",
        ],
        2 => [
            "............",
            "...ssssss...",
            "..ssssssss..",
            "..ssssssss..",
            "..hssssssh..",
            "..sesssses..",
            "..ssssssss..",
            "..hhsmmshh..",
            "..hhhhhhhh..",
            "...hhhhhh...",
            "..ccchhccc..",
            ".cccccccccc.",
            ".cccccccccc.",
        ],
        3 => [
            "....hhhh....",
            "....hhhh....",
            "..hhhhhhhh..",
            "..hhhssshh..",
            "..hssssssh..",
            "..sesssses..",
            "..ssssssss..",
            "..sssmmsss..",
            "...ssssss...",
            "....ssss....",
            "..cccccccc..",
            ".cccccccccc.",
            ".cccccccccc.",
        ],
        _ => [
            "...h.hh.h...",
            "..hhhhhhhh..",
            "..hhhhhhhhh.",
            ".hhshsshsh..",
            "..hssssssh..",
            "..sesssses..",
            "..ssssssss..",
            "..ssmmmmss..",
            "...ssssss...",
            "....ssss....",
            "..cccccccc..",
            ".cccccccccc.",
            ".cccccccccc.",
        ],
    };
    let mut rows: Vec<String> = base.iter().map(|r| r.replace('H', "h")).collect();
    let mut put = |y: usize, text: &str| {
        rows[y] = rows[y].chars().zip(text.chars()).map(|(a, b)| if b == '.' { a } else { b }).collect();
    };
    if looks[3] > 0.45 {
        match age {
            // ผ้าคาดหัวกับขนนก
            0 => {
                put(0, ".......a....");
                put(1, ".......a....");
                put(2, "..rrrrrrrr..");
            }
            // หมวกสาน
            1 => {
                put(0, "....gggg....");
                put(1, "...gGgGgg...");
                put(2, ".GGGGGGGGGG.");
            }
            // หมวกเหล็ก
            2..=4 => {
                put(0, ".....rr.....");
                put(1, "...qqqqqq...");
                put(2, "..qqqqqqqqq.");
                put(3, "..SSSSSSSS..");
            }
            // หมวกเบเรต์
            5 => {
                put(0, "...RRRRRR...");
                put(1, "..RRRRRRRRR.");
                put(2, "..RRRRRRRR..");
            }
            // หมวกทรงสูง
            6 => {
                put(0, "...kkkkkk...");
                put(1, "...kkkkkk...");
                put(2, "...rrrrrr...");
                put(3, ".kkkkkkkkkk.");
            }
            // หูฟัง
            _ => {
                put(1, "...SSSSSS...");
                put(4, ".S........S.");
                put(5, ".u........u.");
                put(6, ".S........S.");
            }
        }
    }
    let rows = rows.into_iter().map(|r| r.replace('s', &skin.to_string()).replace('h', &hair.to_string()));
    pixels(rows.collect(), "face", color)
}

/// ภาพดาวแต่ละดวงในแผนที่ดาว
pub fn planet_icon(p: Planet) -> impl IntoView {
    let (sea, deep, land, high) = match p {
        Planet::Green => ('I', 'u', 'l', 'L'),
        Planet::Ice => ('i', 'I', 'a', 'q'),
        Planet::Lava => ('v', 'V', 'x', 'k'),
        Planet::Ocean => ('u', 'U', 'l', 'g'),
    };
    let size = 23i32;
    let rows = (0..size).map(|y| {
        (0..size)
            .map(|x| {
                let (dx, dy) = (x as f32 - 11.0, y as f32 - 11.0);
                let r = dx.hypot(dy);
                if r > 11.3 {
                    return '.';
                }
                let (fx, fy) = (x as f32 * 0.19 + p as i32 as f32 * 9.3, y as f32 * 0.23);
                let v = gw_world::rng::fbm(77, fx, fy, 3);
                let dry = if p == Planet::Ocean { 0.64 } else { 0.5 };
                let shadow = dx + dy > 9.0;
                match (v > dry, v > dry + 0.1, shadow) {
                    (_, true, _) => high,
                    (true, _, false) => land,
                    (true, _, true) => high,
                    (_, _, true) => deep,
                    _ => sea,
                }
            })
            .collect::<String>()
    });
    pixels(rows.collect(), "planet", String::new())
}
