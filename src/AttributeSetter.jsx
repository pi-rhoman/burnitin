import { useEffect } from "react";
import "./AttributeSetter.css"
function AttributeSetter({
    ref,
    defaultValue,
    name,
    settings
}) {

    function updateProgress(slider) {
        let percent = (slider.value - slider.min)* 100/(slider.max)
        slider.style.setProperty("--progress", percent + "%")
    }

    useEffect(() => {
        console.log(name)
        console.log(defaultValue)
        if (ref.current != null){
            ref.current.value = defaultValue
            updateProgress(ref.current)
        }
    }, [ref]);

    return (
        <section className="AttributeSetter">
            <h2>{name}</h2>
            <div className="settings">
                {settings.map((setting, index) => {
                    return <p key={index}>{setting}</p>
                })}
            </div>
            <input 
                type={"range"} 
                ref={ref} 
                min="1" 
                max="99" 
                defaultValue={defaultValue} 
                id={name}
                onInput={(e) => {updateProgress(e.target)}}
                />
        </section>
    )
}
export default AttributeSetter;