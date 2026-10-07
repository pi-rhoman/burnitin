import { useContext, useState, useEffect, useRef } from "react";
import { SubjectContext } from "./App";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

function Toolbar(){
	const { subject, setSubject } = useContext(SubjectContext)
    const [subjects, setSubjects] = useState([])
    const selectRef = useRef(null)
 
	async function undo() {
		await invoke("undo", {subjectId: subject.id});
	}
	async function redo() {
		await invoke("redo", {subjectId: subject.id});
	}

    async function deleteSubject() {
        await invoke("delete_subject", {subjectId: subject.id});
    }

    async function createSubject() {
        await invoke("create_subject", {});
    }

    async function handleSubjectSelected(subjectId) {
        let subject = await invoke("get_subject", {subjectId: subjectId})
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
        if (selectRef.current != null && subjects.length > 0) {
            handleSubjectSelected(selectRef.current.value)
        }
    }, [subjects])

    return (
		<div>
			<select ref={selectRef} onChange={(e) => handleSubjectSelected(e.target.value)}>
                {
                    subjects.map(([subjectId, subjectName], index) => {
                        return <option key={subjectId} value={subjectId}>{subjectName}</option>
                    })
                }
            </select>
			<button onClick={undo}>Undo</button>
			<button onClick={redo}>Redo</button>
            <button onClick={deleteSubject}>Delete Subject</button>
            <button onClick={createSubject}>New Subject</button>
		</div>
    )

}

export default Toolbar