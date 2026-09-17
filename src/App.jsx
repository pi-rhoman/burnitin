import { useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Tree from "./Tree";
import "./App.css"
function App() {
	const [subject, setSubject] = useState(null);
	const [currentTopic, setCurrentTopic] = useState(null);
	async function save() {
		await invoke("save");
	}

	async function load() {
		await invoke("load");
	}

	async function createSubject() {
		await invoke("create_subject", {difficulty:0, understanding:0, name:""});
		setCurrentTopic(0)
	}
	
	useEffect(() => {
		const subjectCreated = listen("subject-created", (event) => {setSubject(event.payload)})
		const subjectChanged = listen("subject-changed", (event) => {setSubject(event.payload)})
		
		return () => {
			subjectCreated.then((fn) => fn())
			subjectChanged.then((fn) => fn())
		}
	})

	return (
<div id="app">
	<div>
		<button onClick={save}>Save</button>
		<button onClick={load}>Load</button>
		<button onClick={createSubject}>Create Subject</button>
	</div>
	<Tree 
		data={subject} 
		currentTopic={currentTopic}
		setCurrentTopic={setCurrentTopic}
		/>
	
	
</div>
	)
}

export default App;
