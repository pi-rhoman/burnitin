import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import Tree from "./Tree";
import "./App.css"
function App() {
	const [subject, setSubject] = useState(null);
	const [currentTopic, setCurrentTopic] = useState(null);
	async function save() {
		await invoke("save");
	}

	async function load() {
		setSubject(await invoke("load"));
	}

	async function createSubject() {
		setSubject(await invoke("create_subject", {difficulty:0, understanding:0, name:""}));
		setCurrentTopic(0)
	}
	

	return (
<div id="app">
	<div>
		<button onClick={save}>Save</button>
		<button onClick={load}>Load</button>
		<button onClick={createSubject}>Create Subject</button>
	</div>
	<Tree 
		data={subject} 
		setSubject={setSubject}
		currentTopic={currentTopic}
		setCurrentTopic={setCurrentTopic}
		/>
	
	
</div>
	)
}

export default App;
