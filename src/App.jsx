import { createContext, useState, useEffect, useRef } from "react";
import { listen } from "@tauri-apps/api/event";
import Tree from "./Tree";
import "./App.css"
import Toolbar from "./Toolbar";
import InfoBox from "./InfoBox";
export const SubjectContext = createContext(null)
export const CurrentTopicContext = createContext(null)

function App() {
	const [subject, setSubject] = useState(null);
	const [currentTopic, setCurrentTopic] = useState(null);

	useEffect(() => {
		const subjectCreated= listen("subject-created", (event) => {
			setSubject(event.payload);
			setCurrentTopic(event.payload.root.id)
		})
		const subjectChanged = listen("subject-changed", (event) => {
			setSubject(event.payload);
		})

		return () => {
			subjectChanged.then((fn) => fn());
			subjectCreated.then((fn) => fn());
		}
	}, [])

	return (
<div id="app">
	<SubjectContext.Provider value = {{ subject: subject, setSubject: setSubject }}>
		<CurrentTopicContext.Provider value = {{ currentTopic: currentTopic, setCurrentTopic:setCurrentTopic}}>
			<Toolbar />
			<Tree 
				data={subject} 
				/>
		</CurrentTopicContext.Provider>
	</SubjectContext.Provider>
	
</div>
	)
}

export default App;
