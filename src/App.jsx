import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import Tree from "./Tree";

function App() {
	const [subject, setSubject] = useState(null);
	const [name, setName] = useState("");
	const [id, setId] = useState(0);
	const [difficulty, setDifficulty] = useState(0);
	const [understanding, setUnderstanding] = useState(0);
	async function createSubject(){
		setSubject(await invoke("create_subject", {difficulty: difficulty, understanding:understanding, name: name}));
	}
	async function addTopic() {
		setSubject(await invoke("add_subtopic", {difficulty: difficulty, understanding:understanding, name: name, id: id}));
	}
	async function removeSubtopic() {
		setSubject(await invoke("remove_subtopic", {id: id}));
	}

	async function save() {
		await invoke("save");
	}
	async function load() {
		setSubject(await invoke("load"));
	}
	
	async function getParent() {
		setSubject(await invoke("get_parent", {id: id}));
	}
	return (
		<div>
			<form>
				<label>name</label>
				<input type="text" value={name || ""} onChange={(event) => setName(event.target.value)}/>
				<label>ID</label>
				<input type="number" value={id|| 0} onChange={(event) => setId(parseInt(event.target.value))}/>
				<label>difficulty</label>
				<input type="number" value={difficulty || 0} onChange={(event) => setDifficulty(parseInt(event.target.value))}/>
				<label>understanding</label>
				<input type="number" value={understanding || 0} onChange={(event) => setUnderstanding(parseInt(event.target.value))}/>
			</form>
			<button onClick={createSubject}>Create Subject</button>
			<button onClick={save}>Save</button>
			<button onClick={load}>Load</button>
			<button onClick={addTopic}>Add Topic</button>
			<button onClick={removeSubtopic}>Remove Subtopic</button>
			<button onClick={getParent}>Get Parent</button>
			<Tree data={subject} />
		</div>
	)
}

export default App;
