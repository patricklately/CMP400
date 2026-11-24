use serde_json::Value;

fn main() {
    println!("hi, searching:");

    // address of the search, asking for json in IT category only
    let url = "http://127.0.0.1:8080/search?q=python+typeerror&format=json&categories=it";

    // send request and see the reply as json
    let reply = reqwest::blocking::get(url).expect("broke");
    let data: value = reply.json().expect("not valid json");

    // get list of results and say how many there were
    let results = data["results"].as_array().expect("no results list in the reply");
    println!("receieved {} results", results.len());

    // print first 5 results as title and the engine it came from
    for result in results.iter().take(5) {
        println!("- {}  [{}]", result["title"], result["engine"]);
    }

    // print engines that failed
    println!("engines that failed: {}", data["unresponsive_engines"]);
}