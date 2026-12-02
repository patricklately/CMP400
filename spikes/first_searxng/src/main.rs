use serde_json::Value;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
	println!("hi, using searxng now:");

    	// getting the ip from ipify
    	let ip_reply = reqwest::blocking::get("https://api.ipify.org?format=json").expect("couldn't reach api.ipify.org");
    	let ip_data: Value = ip_reply.json().expect("ipify's reply not valid json");
    	let ip = ip_data["ip"].as_str().unwrap_or("unknown");

    	// hide the last 2 bits so the full address isn't seen or saved
    	let parts: Vec<&str> = ip.split('.').collect();
    	let masked_ip = if parts.len() == 4 {
    		format!("{}.{}.x.x", parts[0], parts[1])
    	} else {
        	String::from("hidden")
    	};
    	println!("upstream engines see my public ip: {}", masked_ip);

    	// query searxng
    	let query = "python typeerror";
    	let category = "it";
    	let url = format!(
    	    "http://127.0.0.1:8080/search?q={}&format=json&categories={}",
    	    query.replace(' ', "+"),
    	    category
    	);

    	let reply = reqwest::blocking::get(&url).expect("broke");
    	let data: Value = reply.json().expect("not valid json");
    	let results = data["results"].as_array().expect("no results list in the reply");
    	println!("received {} results", results.len());

    	// then build report
    	let seconds = SystemTime::now()
        	.duration_since(UNIX_EPOCH)
        	.expect("clock is before unix epoch")
        	.as_secs();

    	let mut report = String::new();
    	report.push_str(&format!("time: {}\n", seconds));
    	report.push_str(&format!("query: {}\n", query));
    	report.push_str(&format!("category: {}\n", category));
    	report.push_str(&format!("public ip seen by the engines: {}\n", masked_ip));
    	report.push_str(&format!("number of results: {}\n\n", results.len()));

    	for result in results.iter().take(10) {
        	let title = result["title"].as_str().unwrap_or("(no title)");
        	let engine = result["engine"].as_str().unwrap_or("?");
        	let link = result["url"].as_str().unwrap_or("?");
        	println!("- {}  [{}]", title, engine);
        	report.push_str(&format!("- {} [{}]\n  {}\n", title, engine, link));
    	}	
	
    	report.push_str(&format!("\nengines that failed: {}\n", data["unresponsive_engines"]));
    	println!("engines that failed: {}", data["unresponsive_engines"]);

    	// save the report to file
    	// data folder is in the gitignore so it shouldn't push to github
    	fs::create_dir_all("data").expect("couldn't create the data folder");
    	fs::write("data/results.txt", &report).expect("couldn't write the report to file");
    	println!("saved the report to file");
}