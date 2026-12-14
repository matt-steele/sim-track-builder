// Adds DOM matchers such as toBeInTheDocument() to every component test, and unmounts after each test.
import '@testing-library/jest-dom/vitest'
import { cleanup } from '@testing-library/react'
import { afterEach } from 'vitest'

afterEach(() => cleanup())
