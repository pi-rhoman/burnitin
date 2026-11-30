import { useState, useEffect, useRef, useReducer, useContext, createContext, use} from "react";
import { invoke } from "@tauri-apps/api/core";
import * as d3 from "d3";
import Node from "./Node"
import InfoBox from "./InfoBox";
import { CurrentTopicContext } from "./App";
import { SubjectContext } from "./App";
import "./Tree.css"

export const movingTopicContext = createContext(null);

function Tree({
  data
}) {
	const { subject, setSubject } = useContext(SubjectContext)
	const oldSubject = useRef(null)
	const { currentTopic, setCurrentTopic } = useContext(CurrentTopicContext)
	var [nodes, setNodes] = useState(null);
	var [movingTopic, setMovingTopic] = useState(null);
	var [movingTarget, setMovingTarget] = useState(null);
	var [zoom, setZoom] = useState(400);
	const infoboxRef = useRef()
	
	let svg = useRef("svg");
	let [dragging, setDragging] = useState(false);
	let [svgTransformX, setSvgTransformX] = useState(0);
	let [svgTransformY, setSvgTransformY] = useState(0);

	// return the radius of a node in pixels
	function getRadius(node) {
		return node.data.difficulty * 0.7 + 30
	}
	
	// make the svg zoomable
	function onWheel( e) {
		if (e.target.className.baseVal !== "unzoomable"){
			if (zoom + e.deltaY > 0) {
				setZoom(zoom+ e.deltaY)
			}
		}
	}
	// make the svg draggable
	function onMouseDown (e) {
		if (e.button===0){
			let closeInfoboxError = 0
			if (infoboxRef.current) {
				if (e.target === svg.current) {
					closeInfoboxError = infoboxRef.current.close()
				}
			}
			if (closeInfoboxError === 0) {
				setDragging(true)}
			}
	}


	function onMouseMove(e) {
		if (!dragging) {return}
		var CTM = svg.current.getScreenCTM()
		setSvgTransformX(svgTransformX + e.movementX/CTM.a);
		setSvgTransformY(svgTransformY + e.movementY/CTM.d);
	}
	function onMouseUp (e) {
		if (e.button===0){setDragging(false)}
	}
	function onMouseLeave (e) {
		setDragging(false);
	}

	// give each line a source and destination
	var lineGen = d3.lineRadial()
		.angle(d => d.x * Math.PI / 180)
		.radius(d => d.y)

	useEffect(() => {
		if (data === null) return

		const hierarchy = d3.hierarchy(
			data.root,
			d => d.subtopics
		)


		// First make a temporary layout.
		const tree = d3.tree()
			.nodeSize([1, 1])
			.separation((a, b) => {
				const depth = Math.max(
					Math.min(a.depth, b.depth),
					1
				)

				return (
					getRadius(a) + getRadius(b)
				) / depth
			})

		const root = tree(hierarchy)
		const allNodes = root.descendants()
		const leaves = root.leaves()

		// if (leaves.length < 2) {
		// 	setNodes(root)
		// 	return
		// }

		/*
			D3's x values are linear at this point.

			Work out how large the missing last->first gap
			should be relative to D3's other separation units.
		*/
		const firstLeaf = leaves[0]
		const lastLeaf = leaves[leaves.length - 1]

		function separationUnits(a, b) {
			const depth = Math.max(
				Math.min(a.depth, b.depth),
				1
			)

			return (
				getRadius(a) + getRadius(b)
			) / depth
		}

		const minX = d3.min(allNodes, node => node.x)
		const maxX = d3.max(allNodes, node => node.x)

		const d3Span = maxX - minX

		const wrapUnits =
			separationUnits(lastLeaf, firstLeaf)

		/*
			Treat the D3 span and wrap gap as one complete
			circular coordinate system.
		*/
		const totalUnits =
			d3Span + wrapUnits

		const degreesPerUnit =
			360 / totalUnits

		allNodes.forEach(node => {
			node.x =
				(node.x - minX) * degreesPerUnit
		})

		function angularDifference(a, b) {
			let degrees = Math.abs(a.x - b.x)

			degrees = Math.min(
				degrees,
				360 - degrees
			)

			return degrees * Math.PI / 180
		}

		function requiredLineLength(a, b) {
			const theta =
				angularDifference(a, b)

			const factor =
				a.depth ** 2 +
				b.depth ** 2 -
				2 *
				a.depth *
				b.depth *
				Math.cos(theta)

			// Floating-point protection.
			const denominator =
				Math.sqrt(Math.max(factor, 0))

			if (denominator < 1e-10) {
				return null
			}

			return (
				getRadius(a) +
				getRadius(b)
			) / denominator
		}

		let lineLength = 0

		// Check every non-root pair.
		for (let i = 0; i < allNodes.length; i++) {
			for (let j = i + 1; j < allNodes.length; j++) {
				const a = allNodes[i]
				const b = allNodes[j]

				// if (a.depth === 0 || b.depth === 0) {
				// 	continue
				// }

				const required =
					requiredLineLength(a, b)

				if (required !== null) {
					lineLength = Math.max(
						lineLength,
						required
					)
				}
			}
		}


		allNodes.forEach(node => {
			node.y =
				node.depth * lineLength
		})

		setNodes(root)

	}, [data])

	useEffect(() => {
		if (currentTopic != null) {
			// get topic.x and topic.y
			let topic = nodes?.descendants().find((value) => {return value.data.id == currentTopic})
			if (topic != null) {
				// topic.x is theta and topic.y is r
				let theta = topic.x * Math.PI / 180
				let r = topic.y
				// convert polar coordinates to cartesian
				// 0 degrees is up so we need to switch the sin and cos from normal polar coords
				let x = r* Math.sin(theta)
				let y = -r* Math.cos(theta)

				setSvgTransformX(-x);
				setSvgTransformY(-y);
			}
		}
	}, [currentTopic, nodes])
	useEffect(()=>{
		function handleMouseMove(e) {
			
			if (!svg.current || !nodes || !movingTopic) {
				return
			}
			
			let mousePos = svg.current.createSVGPoint()
			mousePos.x = e.clientX;
			mousePos.y = e.clientY;
			let svgMousePos = mousePos.matrixTransform(svg.current.getScreenCTM().inverse())
			let theta = Math.atan2(svgMousePos.y, svgMousePos.x)
		
			let mousePosPolar = {
				theta: (theta + 5*Math.PI/2) % (2*Math.PI),
				r: Math.sqrt(svgMousePos.x ** 2 + svgMousePos.y ** 2)
			}

			function distanceToMouse(topic) {
				let r1 = -topic.y
				let theta1 = topic.x * Math.PI / 180
				let r2 = mousePosPolar.r
				let theta2 = mousePosPolar.theta
				return Math.sqrt((r1 ** 2) + (r2 ** 2) + (2*r1*r2*Math.cos(theta2-theta1)))
			}
			let nn = nodes?.descendants()
				.reduce((prev, curr) => distanceToMouse(prev) < distanceToMouse(curr) ? prev:curr)
			if (distanceToMouse(nn) < getRadius(nn)){
				setMovingTarget(nn)
			} 
		}

		window.addEventListener("mousemove", handleMouseMove)
		return () => {
			window.removeEventListener("mousemove", handleMouseMove)
		}
	}, [nodes, movingTopic])

	function onClick(e) {
		if (movingTopic) {
			invoke("move_topic", {subjectId: subject.id, id: movingTopic, newParentId: movingTarget.data.id})
			setMovingTopic(null)
			setSubject(oldSubject.current)
		}
	}

	useEffect(() => {
		if (!movingTarget) {
			return
		}
	
		if (!movingTarget.data.isTemp){
			copyMovingTopicTo(movingTarget)
		}


	}, [movingTarget])


	async function copyMovingTopicTo(node) {
		let aAncestors = await invoke("get_ancestors", {subjectId: subject.id, id: movingTopic});
		let bAncestors = await invoke("get_ancestors", {subjectId: subject.id, id: node.data.id});

		if (!oldSubject.current){
			oldSubject.current = {...subject}
		}

		let newRoot = _copyTopic(oldSubject.current.root, movingTopic, aAncestors, oldSubject.current.root, node.data.id, bAncestors)
		newRoot = _removeTopic(newRoot, movingTopic, aAncestors)

		setSubject({
			...subject,
			root: newRoot
		})
	}

	function _copyTopic(aCurrent, aTopicId, aAncestors, bCurrent, bTopicId, bAncestors) {
		if (bCurrent.id == bTopicId) {
			let copiedTopic = getSubtopic(aCurrent, aTopicId, aAncestors);
			if (!copiedTopic) {
				return {
					...bCurrent
				}
			} else {
				copiedTopic = {
					...copiedTopic,
					isTemp:true
				}
				console.log(copiedTopic)
				
				return {
					...bCurrent,
					subtopics: [...bCurrent.subtopics, copiedTopic]
				}
			}
		}

		return {
			...bCurrent,
			subtopics: bCurrent.subtopics
				.map( child => {
					if (child.id == bTopicId || bAncestors.includes(child.id)) {
						return _copyTopic(aCurrent, aTopicId, aAncestors, child, bTopicId, bAncestors)
					} else {
						return child
					}
				})
				
		}
	}

	function getSubtopic( current, topicId, ancestors){
		let ret;
		current.subtopics.forEach((child) => {
			if (ancestors.includes(child.id)) {
				ret = getSubtopic(child, topicId, ancestors)
			} else if (child.id == topicId) {
				ret = child
			}
		})
		return ret
	}

	function _removeTopic(current, topicId, ancestors) {
    	return {
			...current,

			subtopics: current.subtopics
				.filter(child => child.id !== topicId || child.isTemp)
				.map(child => {
					if (ancestors.includes(child.id)) {
						return _removeTopic(child, topicId, ancestors);
					}

					return child;
				})
		};
	}

	return (
		<div className="Tree" >
			<svg 
			viewBox={(-svgTransformX-zoom) + " " + (-svgTransformY-zoom) + " " + zoom*2 + " " + zoom*2}
			ref={svg}
			onMouseLeave={onMouseLeave} 
			onMouseMove={onMouseMove} 
			onMouseDown={onMouseDown} 
			onMouseUp={onMouseUp}
			onWheel = {onWheel}
			onClick = {onClick}
			xmlns:xhtml="http://www.w3.org/1999/svg"
			>
				{ 
					nodes?.links().map((link, index) => {
						return <path 
							key={index} 
							stroke={"black"}
							strokeWidth={2}
							d={lineGen([link.target, link.source])}/>
					})
				}
				{ 
					nodes?.descendants().map((topic, index) => {
						if (topic.data.id !== currentTopic) {
							return (
								<movingTopicContext.Provider key={index} value={{movingTopic: movingTopic, setMovingTopic: setMovingTopic}}>
									<Node 
										topic={topic}
										getRadius={getRadius}
										/>
								</movingTopicContext.Provider>
							)
						}
					})
				}

			</svg>
			{
				nodes?.descendants().map((topic, index) => {
					if (topic.data.id === currentTopic) {
						return (
							<movingTopicContext.Provider key={index} value={{movingTopic: movingTopic, setMovingTopic: setMovingTopic}}>
								<InfoBox
									topic={topic}
									ref={infoboxRef}
									/>
							</movingTopicContext.Provider>
						)
					}
				})
			}
		</div>
	)
}

export default Tree;
