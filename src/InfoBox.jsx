import { useRef, useEffect, useContext, useLayoutEffect, useState } from "react"
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { SubjectContext, CurrentTopicContext } from "./App";
import AttributeSetter from "./AttributeSetter";
import "./Infobox.css"
import closeImage from "./assets/close-x.svg"
import addSubtopicImage from "./assets/add-subtopic.svg"
import deleteImage from "./assets/delete.svg"
function InfoBox({
	topic
}){
	const { subject } = useContext(SubjectContext)
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	const nameRef = useRef();
	const difficultyRef = useRef();
	const understandingRef = useRef();
	const infoBoxRef = useRef();

	async function addSubtopic() {
		console.log("topic added")
		await invoke("add_subtopic", {subjectId: subject.id, id: topic.data.id, name:"new topic"});
	}
	async function deleteTopic() {
		await invoke("remove_topic", {subjectId: subject.id, id:topic.data.id})
	}
	async function setUnderstanding(newUnderstanding){
		await invoke("set_understanding", {subjectId: subject.id, id: topic.data.id, understanding:newUnderstanding});
	}
	async function setDifficulty(newDifficulty){
		console.log("setting difficulty", newDifficulty)
		await invoke("set_difficulty", {subjectId: subject.id, id: topic.data.id, difficulty:newDifficulty});
	}
	async function setName(name) {
		await invoke("set_name", {subjectId: subject.id, id: topic.data.id, name:name});
	}

	function close() {
		setCurrentTopic(null)
	}
	
	useEffect(() => {
		const topicAdded = listen("topic-added", (event) => {
			setCurrentTopic(event.payload);
		})
		
		return () => {
			topicAdded.then((fn) => fn());
		}
	}, [infoBoxRef])
	useLayoutEffect(() => {
		// when the infobox goes away record it's state
		return () => {
			if (nameRef.current != null){
				setName(nameRef.current.value)
			}
			if (difficultyRef.current != null) {
				setDifficulty(Number(difficultyRef.current.value))
			}
			if (understandingRef.current != null) {
				setUnderstanding(Number(understandingRef.current.value))
			}
		}
	}, [])
	
	return (
		<g  
			transform={`rotate(${topic.x}, 0, 0) translate(0, ${-topic.y}) `}
			className="InfoBox"
		> 

			<g 
				transform={`rotate(${-topic.x}, 0, 0)`}
		>
				<foreignObject
					x={"-10em"}
					y={"-10em"}
					// y={-infoBoxRect.height/2}
					width={"20em"}
					height={1}
				>
					    <div
							xmlns="http://www.w3.org/1999/xhtml"
							onMouseDown={(e) => e.stopPropagation()}
							onMouseMove={(e) => e.stopPropagation()}
							ref={infoBoxRef}
							id="InfoboxDiv"
						>
							<header>
								<h1>Topic information</h1>
								<button type={"button"} onClick={close}>
									<img src={closeImage}/>
								</button>
							</header>
							<section>
								<h2>Name</h2>
								<input type={"text"} ref={nameRef} defaultValue={topic.data.name} id="name"/>
							</section>
							{topic.data.subtopics.length==0?
							<AttributeSetter 
								ref={difficultyRef} 
								defaultValue={topic.data.difficulty} 
								name={"Difficulty"}
								settings={["Very easy", "Easy", "Moderate", "Hard", "Very hard"]}
								/>:null}
							{topic.data.subtopics.length==0?
							<AttributeSetter 
								ref={understandingRef} 
								defaultValue={topic.data.understanding} 
								name={"Understanding"}
								settings={["None", "Basic", "Good", "Strong", "Expert"]}
								/>:null}
							<section id="actions">
								<h2>Actions</h2>
								<button type={"button"} onClick={addSubtopic} id="AddSubtopic">
									<img src={addSubtopicImage}/>
									<p>add subtopic</p>
								</button>
								<button type={"button"} onClick={deleteTopic} id="DeleteTopic">
									<img src={deleteImage}/>
									<p>delete topic</p>
								</button>			
							</section>
						</div>
				</foreignObject>
			</g>
		</g>
	)
}
export default InfoBox;
