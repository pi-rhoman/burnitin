import { useRef, useEffect, useContext, useLayoutEffect, useState, Children } from "react"
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { SubjectContext, CurrentTopicContext } from "./App";
import { movingTopicContext } from "./Tree";
import AttributeSetter from "./AttributeSetter";
import "./Infobox.css"
import closeImage from "./assets/close-x.svg"
import addSubtopicImage from "./assets/add-subtopic.svg"
import deleteImage from "./assets/delete.svg"
import moveImage from "./assets/move.svg"
import addParentTopicImage from "./assets/add-parent-topic.svg"
function InfoBox({
	topic
}){
	const { subject, setSubject } = useContext(SubjectContext)
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	const { movingTopic, setMovingTopic } = useContext(movingTopicContext)
	const nameRef = useRef();
	const difficultyRef = useRef();
	const understandingRef = useRef();
	const infoBoxRef = useRef();

	async function addSubtopic() {
		await invoke("add_subtopic", {subjectId: subject.id, id: topic.data.id, name:"new topic"});
	}

	async function addParentTopic() {
		await invoke("add_parent_topic", {subjectId: subject.id, id: topic.data.id, name:"new topic"});
	}
	async function deleteTopic() {
		setCurrentTopic(subject.root)
		await invoke("remove_topic", {subjectId: subject.id, id:topic.data.id})
	}
	async function setUnderstanding(newUnderstanding){
		if (newUnderstanding != topic.data.understanding) {
			await invoke("set_understanding", {subjectId: subject.id, id: topic.data.id, understanding:newUnderstanding});
		}
	}
	async function setDifficulty(newDifficulty){
		if (newDifficulty != topic.data.difficulty){
			await invoke("set_difficulty", {subjectId: subject.id, id: topic.data.id, difficulty:newDifficulty});
		}
	}
	async function setName(name) {
		if (name != topic.data.name) {
			if (name != "") {
				await invoke("set_name", {subjectId: subject.id, id: topic.data.id, name:name});
			}
		}
	}

	function moveTopic(){
		setMovingTopic(currentTopic)
		setCurrentTopic(null)
	}


	function close() {
		setCurrentTopic(null)
	}
	
	useEffect(() => {
		const topicAdded = listen("topic-added", (event) => {
			setCurrentTopic(event.payload);
		})

		function handleNameChanged(e) {
			setName(e.target.value)
		}

		if (nameRef.current != null){
			nameRef.current.addEventListener("change", handleNameChanged)
		}
		function handleDifficultyChanged(e) {
			setDifficulty(Number(e.target.value))
		}

		if (difficultyRef.current != null){
			difficultyRef.current.addEventListener("change", handleDifficultyChanged)
		}

		function handleUnderstandingChanged(e) {
			setUnderstanding(Number(e.target.value))
		}

		if (understandingRef.current != null){
			understandingRef.current.addEventListener("change", handleUnderstandingChanged)
		}
		return () => {
			if (nameRef.current != null) {
				nameRef.current.removeEventListener("change", handleNameChanged)
			}
			if (difficultyRef.current != null) {
				difficultyRef.current.removeEventListener("change", handleDifficultyChanged)
			}
			if (understandingRef.current != null) {
				understandingRef.current.removeEventListener("change", handleUnderstandingChanged)
			}
			topicAdded.then((fn) => fn());
		}
	}, [])
	useLayoutEffect(() => {
		// when the infobox goes away record it's state
		if (nameRef.current != null){
			setName(nameRef.current.value)
		}
		if (difficultyRef.current != null) {
			setDifficulty(Number(difficultyRef.current.value))
		}
		if (understandingRef.current != null) {
			setUnderstanding(Number(understandingRef.current.value))
		}
	}, [currentTopic])
	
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
								<h1>{topic.data.name}</h1>
								<button type={"button"} onClick={close}>
									<img src={closeImage}/>
								</button>
							</header>
							<section>
								<h2>Name</h2>
								<input type={"text"} ref={nameRef} placeholder={topic.data.name} id="name"/>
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
								{topic.data.id !== subject.root.id?
								<button type={"button"} onClick={deleteTopic} id="DeleteTopic">
									<img src={deleteImage}/>
									<p>delete topic</p>
								</button>:null
								}

								{topic.data.id !== subject.root.id?
								<button type={"button"} onClick={moveTopic} id="MoveTopic">
									<img src={moveImage}/>
									<p>move topic</p>
								</button>:null
								}
								<button type={"button"} onClick={addParentTopic} id="AddParentTopic">
									<img src={addParentTopicImage}/>
									<p>add parent</p>
								</button>
							</section>
						</div>
				</foreignObject>
			</g>
		</g>
	)
}
export default InfoBox;
