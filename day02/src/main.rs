use std::collections::HashMap;

mod input_data;

const INPUT_TEST_DATA: &str = "roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv";
const INPUT_PROD_DATA: &str = "ryyrvrbobvovorobrvvobbororboyvvrbobroboborovboryroyorrooorbborboboyooovrrorovrvbrrryooooorrbrorrrybyrrvyrbborooroooryboyvvybybrbrovyrrrobbrbyybrrvrrryovrovyyvyrrborobrvrobryyrborvovrrrroorrrvryryrryyovbvyboybvoorrbybbrvrbvooyoybborbybvboooorvoyrybrbbrrbbryobrrbrrbrrrooyrrrovvrbrrrbrobrobboyrrrbrororbvrrybvoyovyvbbbrooyvbrrooboobrbrbrborrrryrvborboororryvbrrbrrrbbyobbrryoovbbbyoobbryboobrrrborbbrorvyybvborvoorobrbyrrvbyorybbvbyobboryoorrbvorvbbbyvoryorybrbroobrorryyyroorbovbybrrbrrobbbbvorovryrovbrrrrybrorbryboorvboyrvoorrrbrbvovbbvrvrororobbbrrvroooyobvooyvrbrroyrrroryvrbboyrrvorooorybbyvorrorobbrorbborrbbbbvovryvbvbvvooybbboyyrbrvyvrroobobroyoorroyroovoobborrobyroobrboroooovoobbbvrorrrovrbrybbvbyobyrbbybrbyoroyobbbrvrvyrrobyoobrorvyoroborrorroryoyboyvooobbobyvvbyrbrrbbbrroroyrorbvororrooybobroobrrbbrrorbrboobrbobbrboyvvboooryrorvrvrbrbovrrrrbvrorrooroobyoobbyboryrvryrbbrorybyoooorbrrbobbyooryborybvbybrovobroyyovvvrvoyrovryvroybrvvyroyboooybooyorrorbrobobvoyoobyryyryvoobovbyybovybovoryrorrvrorrybyybrrboo";

fn robot(program: &str) -> usize {
    let mut track = "roygbv".chars().cycle().enumerate().skip(1);
    let mut position = 0;

    for target in program.trim().chars() {
        assert!("roygbv".contains(target), "Invalid waypoint: {target}");

        let (index, _) = track.find(|&(_, color)| color == target).unwrap();
        position = index;
    }

    position
}
fn part_two(program: &str) -> String {
    // Consider deriving distances from the colors' positions to avoid maintaining 36 entries.
    let color_map: HashMap<char, HashMap<char, usize>> = HashMap::from([
        ('r', HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)])),
        ('o', HashMap::from([('y', 1), ('g', 2), ('b', 3), ('v', 4), ('r', 5), ('o', 6)])),
        ('y', HashMap::from([('g', 1), ('b', 2), ('v', 3), ('r', 4), ('o', 5), ('y', 6)])),
        ('g', HashMap::from([('b', 1), ('v', 2), ('r', 3), ('o', 4), ('y', 5), ('g', 6)])),
        ('b', HashMap::from([('v', 1), ('r', 2), ('o', 3), ('y', 4), ('g', 5), ('b', 6)])),
        ('v', HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)])),
    ]);

    // A String would let you push chars directly without converting from UTF-8 later.
    let mut result: Vec<u8> = Vec::new();

    // first we get the number of reds cause red has initially the highest distance
    let rs = program.chars().filter(|&chr| chr == 'r').count();
    for _ in 0..rs {
        result.push('r' as u8);
    }

    // Consider a descriptive name and counting each color once instead of repeatedly scanning the program.
    let mut t = program.chars().filter(|&chr| chr != 'r').collect::<Vec<char>>();

    // we start with red
    let mut crnt = color_map.get(&'r').unwrap();
    loop {
        if t.is_empty() {
            break;
        }

        // Invalid characters cannot match a color, so validate the input to avoid an infinite loop.
        // Consider finding the furthest available color without sorting the whole map each time.
        let mut inner_order = crnt.iter().collect::<Vec<_>>();
        inner_order.sort_by_key(|(_, distance)| std::cmp::Reverse(**distance));
        'outer: for (color, _) in inner_order {
            let found = t.iter().find(|&chr| chr == color);
            if found.is_some() {
                for _ in 0..t.iter().filter(|&chr| chr == color).count() {
                    result.push(*color as u8);
                }
                t.retain(|&chr| chr != *color);
                crnt = color_map.get(color).unwrap();
                break 'outer;
            }
        }
    }

    String::from_utf8(result).unwrap()
}

fn main() {
    assert_eq!(part_two("rybryb"), "rrbbyy");
    assert_eq!(part_two("vrvbvg"), "rvvvbg");
    // assert_eq!(robot("obbvb"), 16);
    // assert_eq!(robot("roygbv"), 11);
    // assert_eq!(robot("vbgyor"), 30);
    // assert_eq!(robot("vvvvvv"), 35);
    //
    // println!("{}", robot(INPUT_PROD_DATA));
    println!("{}", robot(part_two(INPUT_PROD_DATA).as_str()));
}
