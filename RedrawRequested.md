RedrawRequested
	self.update()
		calc dt (limit to 100ms)
		create frame timing
		app update() [Handled differently with zgui]
			set some app state like loaded model, fps, etc.
			use controller to update scene camera
		engine update(dt)
			process load event (async)
			update frame timing
			scene update()
                update world matrix (heirarchy walk)
                update shader defines (basically environment settings)
                update gpu buffers (update lighting/environment uniforms)
			reset input state
	
	app render()
        engine begin frame
        render frame

	engine end_frame()
