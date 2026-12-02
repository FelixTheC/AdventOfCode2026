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

fn main() {
    assert_eq!(robot("obbvb"), 16);
    assert_eq!(robot("roygbv"), 11);
    assert_eq!(robot("vbgyor"), 30);
    assert_eq!(robot("vvvvvv"), 35);

    println!("{}", robot(INPUT_PROD_DATA));
}
