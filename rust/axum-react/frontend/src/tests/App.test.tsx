import { render, screen } from '@testing-library/react';
import App from '../App';
import { describe, expect, it } from 'vitest';

describe('App', () => {
    it('renders Todo App heading', () => {
        render(<App />);
        expect(screen.getByRole('heading', { name: /todo app/i })).toBeVisible();
    });
});