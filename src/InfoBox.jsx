import { useRef, useEffect, useContext, useLayoutEffect, useImperativeHandle} from "react"
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { SubjectContext, CurrentTopicContext } from "./App";
import { movingTopicContext } from "./Tree";
import AttributeSetter from "./AttributeSetter";
import "./InfoBox.css"
import closeImage from "./assets/close-x.svg"
import addSubtopicImage from "./assets/add-subtopic.svg"
import deleteImage from "./assets/delete.svg"
import moveImage from "./assets/move.svg"
import addParentTopicImage from "./assets/add-parent-topic.svg"
function InfoBox({
	topic,
	ref
}){
	const { subject, setSubject } = useContext(SubjectContext)
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	const { movingTopic, setMovingTopic } = useContext(movingTopicContext)
	const nameRef = useRef();
	const difficultyRef = useRef();
	const understandingRef = useRef();
	const infoBoxRef = useRef();

	useImperativeHandle(ref, () => ({
		close() {
			close();
		},
	}))

	function close() {
		setCurrentTopic(null)
	}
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
		await invoke("set_name", {subjectId: subject.id, id: topic.data.id, name:name})
			.catch(err => {
				if (err == "action not permitted: Cannot set name to empty string") {
					return
				} else if (err = "action not permitted: The topic is already named that") {
					return
				} else {
					throw err
				}
			});
	}

	function moveTopic(){
		setMovingTopic(currentTopic)
		setCurrentTopic(null)
	}
	
	useEffect(() => {
		const topicAdded = listen("topic-added", (event) => {
			setCurrentTopic(event.payload);
		})

		return () => {
			topicAdded.then((fn) => fn());
		}
	}, [])
	useLayoutEffect(() => {
		// when the infobox goes away record it's state
		return () => {
			// don't try to record the state of a deleted node
			invoke("get_topic_id", {subjectId: subject.id, id: topic.data.id}).
				catch(err => {
					if (err.includes("no node by id:")) {
						return
					} else {
						throw err
					}	
				})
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
	}, [currentTopic])
	
	return (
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
	)
}
export default InfoBox;
