import { createContext, useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Tree from "./Tree";
import "./App.css"
export const SubjectContext = createContext(null)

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
		const subjectChanged = listen("subject-changed", (event) => {setSubject(event.payload)})
		
		return () => {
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
	<SubjectContext.Provider value = {{ subject: subject }}>
		<Tree 
			data={subject} 
			currentTopic={currentTopic}
			setCurrentTopic={setCurrentTopic}
			/>
	</SubjectContext.Provider>
	
	
</div>
	)
}

export default App;
