import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

function App() {
	const [subject, setSubject] = useState(null);
	const [name, setName] = useState("");
	const [parentName, setParentName] = useState("");
	const [difficulty, setDifficulty] = useState(0);
	const [understanding, setUnderstanding] = useState(0);
	async function createSubject(){
		setSubject(await invoke("create_subject", {difficulty: difficulty, understanding:understanding, name: name}));
	}
	async function addTopic() {
		await invoke("add_subtopic", {difficulty: difficulty, understanding:understanding, name: name, parentName: parentName});
	}
	async function removeTopic() {
		await invoke("remove_topic", {name: name});
	}

	async function save() {
		await invoke("save");
	}
	
	return (
		<div>
			<form>
				<label>name</label>
				<input type="text" value={name || ""} onChange={(event) => setName(event.target.value)}/>
				<label>parent name</label>
				<input type="text" value={parentName || ""} onChange={(event) => setParentName(event.target.value)}/>
				<label>difficulty</label>
				<input type="number" value={difficulty || 0} onChange={(event) => setDifficulty(parseInt(event.target.value))}/>
				<label>understanding</label>
				<input type="number" value={understanding || 0} onChange={(event) => setUnderstanding(parseInt(event.target.value))}/>
			</form>
			<button onClick={createSubject}>Create Subject</button>
			<button onClick={save}>Save</button>
			<button onClick={addTopic}>Add Topic</button>
			<button onClick={removeTopic}>Remove Topic</button>
			<p>The subject is:{JSON.stringify(subject)}</p>
		</div>
	)
}

export default App;
