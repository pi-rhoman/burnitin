import { createContext, useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Tree from "./Tree";
import "./App.css"
export const SubjectContext = createContext(null)

function App() {
	const [subject, setSubject] = useState(null);
	const [currentTopic, setCurrentTopic] = useState(null);
	async function move_topic() {
		await invoke("move_topic", {subjectId: subject.id, id: currentTopic, newParent: 2});
	}


	async function undo() {
		await invoke("undo", {subjectId: subject.id});
	}
	async function redo() {
		await invoke("redo", {subjectId: subject.id});
	}

	async function createSubject() {
		await invoke("create_subject");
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
		<button onClick={move_topic}>Move Topic</button>
		<button onClick={undo}>Undo</button>
		<button onClick={redo}>Redo</button>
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
