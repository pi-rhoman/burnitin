import { useContext, useState, useEffect, useRef } from "react";
import { SubjectContext } from "./App";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./Toolbar.css"
import deleteImage from "./assets/delete.svg"
import undoImage from "./assets/undo.svg"
import redoImage from "./assets/redo.svg"

function Toolbar(){
	const { subject, setSubject } = useContext(SubjectContext)
    const [subjects, setSubjects] = useState([])
    const selectRef = useRef(null)

 
	async function undo() {
		let subjectId = await invoke("undo", {subjectId: subject.id});
        handleSubjectSelected(subjectId)
	}
	async function redo() {
		let subjectId = await invoke("redo", {subjectId: subject.id});
        handleSubjectSelected(subjectId)
	}

    async function deleteSubject() {
        await invoke("delete_subject", {subjectId: subject.id});
    }

    async function handleSubjectSelected(subjectId) {
        if (subjectId == "New Subject") {
            subjectId = await invoke("create_subject", {});
        }
        let subject = await invoke("get_subject", {subjectId: subjectId})
        console.log(subject)
        setSubject(subject)
    }

    async function fetchSubjectIds() {
        let subjectIds = await invoke("get_subject_ids", {});
        let subjectPromises = subjectIds.map(async (subjectId) => {
            return [subjectId, await invoke("get_subject_name", {subjectId: subjectId})]
        })
        let subjects = await Promise.all(subjectPromises)
        setSubjects(subjects)
    }

	useEffect(() => {
        const subjectListChanged= listen("subject-list-changed", (event) => {
            fetchSubjectIds()
        })

        fetchSubjectIds()
	}, [])


    useEffect(() => {
        if (subject != null){
            selectRef.current.value = subject.id
        } else {
		selectRef.current.value = null
	}
    }, [subject, subjects])
    return (
	<div className="Toolbar">
		<select 
		    ref={selectRef} 
	    	defaultValue=""
	    	onChange={(e) => handleSubjectSelected(e.target.value)}
                >
                
                <optgroup>
                    {
                        subjects.map(([subjectId, subjectName], index) => {
                            return <option key={subjectId} value={subjectId}>{subjectName}</option>
                        })
                    }
                </optgroup>
                <optgroup>
                    <option value="New Subject" onClick={(e) => handleSubjectSelected(e.target.value)}>Create Subject</option>
                </optgroup>
        </select>
        <div>
            <button onClick={undo}>
                <img src={undoImage} alt="Undo" />
            </button>
            <button onClick={redo}>
                <img src={redoImage} alt="Redo" />
            </button>
        </div>
        <button onClick={deleteSubject} id="DeleteSubject">
            <img src={deleteImage} alt="Delete Subject" />
        </button>
	</div>
    )

}

export default Toolbar
