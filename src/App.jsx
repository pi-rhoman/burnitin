import { createContext, useState, useEffect, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Tree from "./Tree";
import "./App.css"
export const SubjectContext = createContext(null)
export const CurrentTopicContext = createContext(null)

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

	async function newSubject() {
		await invoke("create_subject");
	}
	

	useEffect(() => {
		const subjectCreated= listen("subject-created", (event) => {
			setSubject(event.payload);
			setCurrentTopic(event.payload.root.id)
		})
		const subjectChanged = listen("subject-changed", (event) => {
			setSubject(event.payload);
		})

		async function get_subject_ids() {
			let subject_ids =await invoke("get_subject_ids", {});
			setSubject(await invoke("get_subject", {subjectId:subject_ids[0]}))
		}
		get_subject_ids();
		return () => {
			subjectChanged.then((fn) => fn());
			subjectCreated.then((fn) => fn());
		}
	}, [])

	return (
<div id="app">
	<div>
		<button onClick={move_topic}>Move Topic</button>
		<button onClick={undo}>Undo</button>
		<button onClick={redo}>Redo</button>
		<button onClick={newSubject}>New Subject</button>
		<input type="text" onChange={() => {}}/>
	</div>
	<CurrentTopicContext.Provider value = {{ currentTopic: currentTopic, setCurrentTopic:setCurrentTopic}}>
		<SubjectContext.Provider value = {{ subject: subject }}>
			<Tree 
				data={subject} 
				/>
		</SubjectContext.Provider>
	</CurrentTopicContext.Provider>
	
</div>
	)
}

export default App;
