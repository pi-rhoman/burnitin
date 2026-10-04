import { useContext, useState, useEffect, useRef } from "react";
import { SubjectContext } from "./App";
import { invoke } from "@tauri-apps/api/core";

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

    async function handleSubjectSelected(subjectId) {
        let subject = await invoke("get_subject", {subjectId: subjectId})
        setSubject(subject)
    }
	useEffect(() => {
		async function fetchSubjectIds() {
			let subjectIds = await invoke("get_subject_ids", {});
            let subjectPromises = subjectIds.map(async (subjectId) => {
                return [subjectId, await invoke("get_subject_name", {subjectId: subjectId})]
            })
            let subjects = await Promise.all(subjectPromises)
            setSubjects(subjects)
		}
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
		</div>
    )

}

export default Toolbar